//! N26 designed slides: free objects (text boxes, shapes, pictures, video, drawn lines) on a 16:9 slide, with
//! animation steps (`anim`: entrances, exits, emphasis, motion, played one click group per Next) and a transition
//! per slide. Pure model; the editor's logic is
//! `edit`, the drawing `render::design`. Places are in % of the slide, as the stage layout editor's (`PctRect`), so
//! its snapping and resizing helpers (`stage::geom`) work here too.
pub mod anim;
pub mod edit;
pub mod rich;
#[path = "../strings/design.rs"]
pub mod strings;

use crate::model::AssetId;
pub use crate::stage::PctRect;
pub use anim::{Anim, AnimKind, Effect, MotionPath, Play, Pose, Seg, Start};
pub use rich::{Cell, Para, Run, Table};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Most objects one slide holds, and slides one item holds.
pub const MAX_OBJECTS: usize = 60;
pub const MAX_SLIDES: usize = 200;
/// Text sizes a text box may have, in pixels on a 1080p screen.
pub const SIZE_MIN: f32 = 8.0;
pub const SIZE_MAX: f32 = 400.0;

/// One designed slide.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(from = "DesignWire")]
pub struct Design {
    /// Drawn in order: later objects on top.
    #[serde(default)]
    pub objects: Vec<Obj>,
    #[serde(default)]
    pub transition: Transition,
    /// The slide's notes for the stage screen and the operator.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    /// The objects' animation steps, in order (`anim`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub anims: Vec<Anim>,
    /// Turns to the next slide by itself this long (ms) after it is fully shown (PowerPoint's "After", LibreOffice's
    /// automatic page change). `None`: waits for Next.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub advance_ms: Option<u32>,
}

/// A stored slide as read, before old builds become steps.
#[derive(Deserialize)]
struct DesignWire {
    #[serde(default)]
    objects: Vec<Obj>,
    #[serde(default)]
    transition: Transition,
    #[serde(default)]
    notes: String,
    #[serde(default)]
    anims: Vec<Anim>,
    #[serde(default)]
    advance_ms: Option<u32>,
}

impl From<DesignWire> for Design {
    fn from(w: DesignWire) -> Design {
        let mut d = Design { objects: w.objects, transition: w.transition, notes: w.notes, anims: w.anims, advance_ms: w.advance_ms };
        d.upgrade_builds();
        d
    }
}

/// One object on a slide.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Obj {
    pub id: Uuid,
    pub kind: ObjKind,
    /// The object before it is turned, in % of the slide.
    pub rect: PctRect,
    /// Degrees clockwise, about the middle.
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub rotation: f32,
    /// 0–100.
    #[serde(default = "hundred")]
    pub opacity: u8,
    #[serde(default)]
    pub look: Look,
    /// 1.0 builds, read only: 1, 2…: appeared on that Next. Loading turns them into `Design::anims` and sets 0.
    #[serde(default, skip_serializing)]
    pub build: u16,
    /// Mirrored left to right / top to bottom (shapes, pictures and lines; words stay readable).
    #[serde(default, skip_serializing_if = "is_false")]
    pub flip_h: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub flip_v: bool,
}

fn is_false(v: &bool) -> bool { !*v }

fn hundred() -> u8 { 100 }
fn is_zero_f(v: &f32) -> bool { *v == 0.0 }

/// What an object is.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ObjKind {
    /// Words. `paras` (1.2), when not empty, are the same words line by line with looks of their own (`rich`).
    Text { text: String, #[serde(default)] style: TextStyle, #[serde(default, skip_serializing_if = "Vec::is_empty")] paras: Vec<Para> },
    /// A table (1.2).
    Table { table: Table },
    Shape { shape: Shape },
    Picture { asset: AssetId, #[serde(default)] fit: Fit },
    /// A video on the slide. The room shows its first frame (`thumb`) where it sits.
    Video { asset: AssetId, #[serde(default, skip_serializing_if = "Option::is_none")] thumb: Option<AssetId>, #[serde(default)] looped: bool },
    /// A drawn line: points in 0–1 of the object's box.
    Path { points: Vec<(f32, f32)>, #[serde(default = "path_width")] width: f32, #[serde(default = "white")] color: String },
    /// A web page (shown as its address until pages can be drawn).
    Web { url: String },
    /// Made by a newer RustyPresenter: kept, not drawn.
    #[serde(other)]
    Unknown,
}

fn path_width() -> f32 { 8.0 }
fn white() -> String { "#ffffff".into() }

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Shape { #[default] Rect, Ellipse, Triangle, Line, Arrow }

/// How a picture fills its box.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Fit { #[default] Fit, Fill, Stretch }

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum HAlign { Left, #[default] Center, Right }

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum VAlign { Top, #[default] Middle, Bottom }

/// How a text box's words look.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct TextStyle {
    /// Empty: the theme's font.
    pub font: String,
    /// Pixels on a 1080p screen.
    pub size: f32,
    pub color: String,
    pub bold: bool,
    pub italic: bool,
    pub align: HAlign,
    pub valign: VAlign,
    /// Words too long for the box get smaller instead of running out of it.
    pub shrink: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub underline: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub strike: bool,
    /// Line spacing, times single spacing.
    #[serde(skip_serializing_if = "is_one")]
    pub line: f32,
}

fn is_one(v: &f32) -> bool { *v == 1.0 }

impl Default for TextStyle {
    fn default() -> Self {
        TextStyle { font: String::new(), size: 72.0, color: "#ffffff".into(), bold: false, italic: false, align: HAlign::Center, valign: VAlign::Middle, shrink: true, underline: false, strike: false, line: 1.0 }
    }
}

/// An object's fill, outline, shadow and soft edges.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct Look {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outline: Option<Outline>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow: Option<ObjShadow>,
    /// How far in from the edges the object fades out, in 1080p pixels; 0 = sharp.
    #[serde(skip_serializing_if = "is_zero_f")]
    pub soft: f32,
    /// Rounded corners of a box or rectangle, in 1080p pixels.
    #[serde(skip_serializing_if = "is_zero_f")]
    pub radius: f32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Outline { pub color: String, pub width: f32 }

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct ObjShadow { pub color: String, pub blur: f32, pub dx: f32, pub dy: f32, pub opacity: u8 }

impl Default for ObjShadow {
    fn default() -> Self { ObjShadow { color: "#000000".into(), blur: 16.0, dx: 6.0, dy: 6.0, opacity: 70 } }
}

/// How the room changes to this slide.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct Transition {
    pub kind: TransitionKind,
    pub ms: u32,
    /// Which way a push, wipe, cover or uncover moves (the new slide comes in from the other side); for a split,
    /// Left/Right open sideways and Up/Down open up and down.
    #[serde(skip_serializing_if = "Dir::is_left")]
    pub dir: Dir,
}

impl Default for Transition {
    fn default() -> Self { Transition { kind: TransitionKind::Fade, ms: 400, dir: Dir::Left } }
}

/// The longest transition offered.
pub const TRANSITION_MAX_MS: u32 = 5000;

/// How a slide comes in. Cover: the new slide moves in over the old; Uncover: the old one moves off it; Split:
/// the new one opens from the middle; Zoom: it grows from the middle; Dissolve plays as a fade.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum TransitionKind {
    #[default]
    Fade, Cut, Black, Push, Wipe, Cover, Uncover, Split, Zoom,
    /// Also what a kind from a newer version loads as (so it is last).
    #[serde(other)]
    Dissolve,
}

impl TransitionKind {
    /// Every kind, in the order the pickers offer them.
    pub const ALL: [TransitionKind; 10] = [TransitionKind::Fade, TransitionKind::Cut, TransitionKind::Black, TransitionKind::Push, TransitionKind::Wipe,
        TransitionKind::Cover, TransitionKind::Uncover, TransitionKind::Split, TransitionKind::Zoom, TransitionKind::Dissolve];

    /// Its place in `ALL` (the pickers' index).
    pub fn index(self) -> i32 { Self::ALL.iter().position(|k| *k == self).unwrap_or(0) as i32 }
    pub fn from_index(i: i32) -> TransitionKind { Self::ALL[i.clamp(0, Self::ALL.len() as i32 - 1) as usize] }
    /// The slide faces move or are cut while it runs (the rest are fades or cuts).
    pub fn moves(self) -> bool { matches!(self, TransitionKind::Push | TransitionKind::Wipe | TransitionKind::Cover | TransitionKind::Uncover | TransitionKind::Split | TransitionKind::Zoom) }
    /// It goes one way (`Transition::dir`).
    pub fn has_dir(self) -> bool { self.moves() && self != TransitionKind::Zoom }
}

/// The way a push or wipe moves.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Dir { #[default] Left, Right, Up, Down }

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::Left, Dir::Right, Dir::Up, Dir::Down];
    pub fn index(self) -> i32 { Self::ALL.iter().position(|d| *d == self).unwrap_or(0) as i32 }
    pub fn from_index(i: i32) -> Dir { Self::ALL[i.clamp(0, 3) as usize] }
    pub fn reverse(self) -> Dir { match self { Dir::Left => Dir::Right, Dir::Right => Dir::Left, Dir::Up => Dir::Down, Dir::Down => Dir::Up } }
    /// One step the way it moves, as (x, y) on screen (y down).
    pub fn step(self) -> (f32, f32) { match self { Dir::Left => (-1.0, 0.0), Dir::Right => (1.0, 0.0), Dir::Up => (0.0, -1.0), Dir::Down => (0.0, 1.0) } }
    fn is_left(&self) -> bool { *self == Dir::Left }
}

impl Obj {
    /// A new object of `kind` at `rect`, fully shown, no look.
    pub fn new(kind: ObjKind, rect: PctRect) -> Obj { Obj { id: Uuid::new_v4(), kind, rect, rotation: 0.0, opacity: 100, look: Look::default(), build: 0, flip_h: false, flip_v: false } }

    pub fn text_style(&self) -> Option<&TextStyle> { match &self.kind { ObjKind::Text { style, .. } => Some(style), ObjKind::Table { table } => Some(&table.style), _ => None } }
}

impl ObjKind {
    /// Words in one look.
    pub fn text(text: impl Into<String>, style: TextStyle) -> ObjKind { ObjKind::Text { text: text.into(), style, paras: vec![] } }

    /// Words with looks of their own (`paras`, kept only when they differ from the box's look).
    pub fn rich(paras: Vec<Para>, style: TextStyle) -> ObjKind {
        let text = rich::plain(&paras);
        let paras = rich::retext(&paras, &text);
        ObjKind::Text { text, style, paras }
    }
}

impl Design {
    /// How many Nexts the slide's steps take (0: none): one per OnClick step.
    pub fn steps(&self) -> u16 { self.anims.iter().filter(|a| a.start == Start::OnClick).count().min(usize::from(u16::MAX)) as u16 }

    /// The slide as shown after `step` Nexts (and the steps that play by themselves first): hidden objects left
    /// out, moved, grown and turned ones where they ended, no steps. Past the last step: as after the last.
    pub fn at_step(&self, step: u16) -> Design {
        if self.anims.iter().any(|a| a.para.is_some()) { return self.split_paras().at_step(step) }
        let st = self.states_after(usize::from(step.min(self.steps())));
        let objects = self.objects.iter().zip(&st).filter(|(_, s)| s.shown).map(|(o, s)| anim::posed(o, s)).collect();
        // Only what the room draws: the notes and the time go on the `Slide` itself (`slides::design_slides`), so
        // changing them while the item is live is a notes-only change, not a different slide on screen.
        Design { objects, anims: vec![], notes: String::new(), advance_ms: None, ..self.clone() }
    }

    /// The slide's words, top to bottom, for the stage screen and the phone.
    pub fn words(&self) -> String {
        let mut texts: Vec<(&PctRect, String)> = self.objects.iter().filter_map(|o| match &o.kind {
            // Paragraphs still to come in (a paragraph build) are left out.
            ObjKind::Text { paras, .. } if paras.iter().any(|p| p.hidden) => {
                let shown: Vec<String> = paras.iter().filter(|p| !p.hidden).map(Para::line_text).collect();
                Some((&o.rect, shown.join("\n").trim().to_string())).filter(|(_, t)| !t.is_empty())
            }
            ObjKind::Text { text, .. } if !text.trim().is_empty() => Some((&o.rect, text.trim().to_string())),
            ObjKind::Table { table } => Some((&o.rect, table.words())).filter(|(_, t)| !t.is_empty()),
            _ => None,
        }).collect();
        texts.sort_by(|a, b| a.0.y.total_cmp(&b.0.y).then(a.0.x.total_cmp(&b.0.x)));
        texts.into_iter().map(|(_, t)| t).collect::<Vec<_>>().join("\n")
    }

    /// Every file the slide uses.
    pub fn assets(&self) -> Vec<AssetId> {
        self.objects.iter().flat_map(|o| match &o.kind {
            ObjKind::Picture { asset, .. } => vec![asset.clone()],
            ObjKind::Video { asset, thumb, .. } => std::iter::once(asset.clone()).chain(thumb.clone()).collect(),
            _ => vec![],
        }).collect()
    }

    /// Makes a stored slide safe to draw: sizes and numbers in range, at most `MAX_OBJECTS`. True when changed.
    pub fn sanitise(&mut self) -> bool {
        let before = self.clone();
        self.objects.truncate(MAX_OBJECTS);
        for o in &mut self.objects {
            o.rect = sane_rect(o.rect);
            if !o.rotation.is_finite() { o.rotation = 0.0 }
            o.rotation = ((o.rotation + 180.0).rem_euclid(360.0)) - 180.0;
            o.opacity = o.opacity.min(100);
            let l = &mut o.look;
            l.soft = finite(l.soft, 0.0).clamp(0.0, 400.0);
            l.radius = finite(l.radius, 0.0).clamp(0.0, 1000.0);
            if let Some(ol) = &mut l.outline { ol.width = finite(ol.width, 4.0).clamp(0.0, 100.0) }
            if let Some(s) = &mut l.shadow { s.blur = finite(s.blur, 16.0).clamp(0.0, 200.0); s.dx = finite(s.dx, 0.0).clamp(-200.0, 200.0); s.dy = finite(s.dy, 0.0).clamp(-200.0, 200.0); s.opacity = s.opacity.min(100) }
            match &mut o.kind {
                ObjKind::Text { text, style, paras } => {
                    rich::sanitise(paras);
                    if !paras.is_empty() && rich::plain(paras) != *text { paras.clear() }
                    style.size = finite(style.size, 72.0).clamp(SIZE_MIN, SIZE_MAX);
                    style.line = finite(style.line, 1.0).clamp(0.5, 5.0);
                }
                ObjKind::Table { table } => table.sanitise(),
                ObjKind::Path { points, width, .. } => {
                    *width = finite(*width, 8.0).clamp(1.0, 100.0);
                    points.retain(|p| p.0.is_finite() && p.1.is_finite());
                    for p in points.iter_mut() { *p = (p.0.clamp(0.0, 1.0), p.1.clamp(0.0, 1.0)) }
                    points.truncate(2000);
                }
                _ => {}
            }
        }
        self.transition.ms = self.transition.ms.min(TRANSITION_MAX_MS);
        if let Some(ms) = &mut self.advance_ms { *ms = (*ms).min(crate::model::ADVANCE_MAX_MS) }
        self.upgrade_builds();
        self.sanitise_anims();
        *self != before
    }
}

fn finite(v: f32, d: f32) -> f32 { if v.is_finite() { v } else { d } }

/// A place that can be drawn: a number everywhere, at least 1 % each way, not wholly off the slide.
fn sane_rect(r: PctRect) -> PctRect {
    let (w, h) = (finite(r.w, 30.0).clamp(1.0, 400.0), finite(r.h, 15.0).clamp(1.0, 400.0));
    PctRect { x: finite(r.x, 0.0).clamp(-w + 1.0, 99.0), y: finite(r.y, 0.0).clamp(-h + 1.0, 99.0), w, h }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(t: &str, build: u16) -> Obj {
        Obj { build, ..Obj::new(ObjKind::text(t, TextStyle::default()), PctRect::new(10.0, 10.0, 50.0, 20.0)) }
    }

    #[test]
    fn steps_count_distinct_builds_and_at_step_shows_them_in_order() {
        let mut d = Design { objects: vec![text("title", 0), text("one", 1), text("two", 4), text("two too", 4)], ..Default::default() };
        d.upgrade_builds();
        assert_eq!(d.steps(), 2);
        let words = |s| d.at_step(s).objects.iter().map(|o| match &o.kind { ObjKind::Text { text, .. } => text.clone(), _ => String::new() }).collect::<Vec<_>>();
        assert_eq!(words(0), ["title"]);
        assert_eq!(words(1), ["title", "one"]);
        assert_eq!(words(2), ["title", "one", "two", "two too"]);
        assert_eq!(words(9), words(2), "past the last step: everything");
        assert_eq!(Design::default().steps(), 0);
    }

    #[test]
    fn a_slide_round_trips_and_writes_little() {
        let d = Design { objects: vec![text("Hi", 0)], ..Default::default() };
        let json = serde_json::to_value(&d).unwrap();
        assert!(json["objects"][0].get("build").is_none() && json["objects"][0].get("rotation").is_none());
        assert_eq!(serde_json::from_value::<Design>(json).unwrap(), d);
        let old: Design = serde_json::from_str(r#"{"objects":[{"id":"00000000-0000-0000-0000-000000000001","kind":{"type":"shape","shape":"ellipse"},"rect":{"x":0,"y":0,"w":10,"h":10}}]}"#).unwrap();
        assert_eq!((old.objects[0].opacity, old.transition), (100, Transition::default()));
    }

    #[test]
    fn a_transition_writes_its_way_only_when_it_is_not_left() {
        let t = Transition { kind: TransitionKind::Fade, ms: 700, dir: Dir::Left };
        assert_eq!(serde_json::to_value(t).unwrap(), serde_json::json!({ "kind": "fade", "ms": 700 }));
        let t = Transition { kind: TransitionKind::Push, ms: 700, dir: Dir::Up };
        let json = serde_json::to_value(t).unwrap();
        assert_eq!(json, serde_json::json!({ "kind": "push", "ms": 700, "dir": "up" }));
        assert_eq!(serde_json::from_value::<Transition>(json).unwrap(), t);
        assert_eq!((TransitionKind::from_index(TransitionKind::Wipe.index()), Dir::from_index(9)), (TransitionKind::Wipe, Dir::Down));
    }

    #[test]
    fn an_object_kind_from_a_newer_version_loads_as_unknown() {
        let d: Design = serde_json::from_str(r#"{"objects":[{"id":"00000000-0000-0000-0000-000000000001","kind":{"type":"hologram","x":1},"rect":{"x":0,"y":0,"w":10,"h":10}}]}"#).unwrap();
        assert_eq!(d.objects[0].kind, ObjKind::Unknown);
    }

    #[test]
    fn words_read_top_to_bottom() {
        let mut low = text("second", 0);
        low.rect.y = 70.0;
        let d = Design { objects: vec![low, text("first", 0), Obj::new(ObjKind::Shape { shape: Shape::Rect }, PctRect::new(0.0, 0.0, 5.0, 5.0))], ..Default::default() };
        assert_eq!(d.words(), "first\nsecond");
    }

    #[test]
    fn sanitise_fixes_numbers_and_leaves_good_slides_alone() {
        let mut good = Design { objects: vec![text("ok", 0)], ..Default::default() };
        assert!(!good.sanitise());
        let mut o = text("x", 0);
        o.rect = PctRect::new(f32::NAN, 500.0, -3.0, f32::INFINITY);
        o.rotation = 540.0;
        o.opacity = 250;
        if let ObjKind::Text { style, .. } = &mut o.kind { style.size = 9000.0 }
        let mut d = Design { objects: vec![o], transition: Transition { kind: TransitionKind::Cut, ms: 99_999, ..Default::default() }, ..Default::default() };
        assert!(d.sanitise());
        let o = &d.objects[0];
        assert_eq!((o.rect.x, o.rect.y, o.rect.w, o.rect.h), (0.0, 99.0, 1.0, 15.0));
        assert_eq!((o.rotation, o.opacity, o.text_style().unwrap().size, d.transition.ms), (-180.0, 100, SIZE_MAX, TRANSITION_MAX_MS));
    }
}

#[cfg(test)]
mod slide_tests {
    use super::*;
    use crate::model::SlideContent;

    #[test]
    fn an_item_shows_each_build_as_its_own_next() {
        let t = |s: &str, build| Obj { build, ..Obj::new(ObjKind::text(s, TextStyle::default()), PctRect::new(0.0, 0.0, 50.0, 20.0)) };
        let mut d = Design { objects: vec![t("title", 0), t("point", 1)], notes: "Pray first".into(), ..Default::default() };
        d.upgrade_builds();
        let slides = crate::slides::design_slides(&[d, Design::default()]);
        assert_eq!(slides.iter().map(|s| s.label.as_str()).collect::<Vec<_>>(), ["Slide 1", "Slide 1 · 1 of 1", "Slide 2"]);
        assert!(matches!(&slides[0].content, SlideContent::Design { design, step: 0, steps: 1, .. } if design.objects.len() == 1));
        assert!(matches!(&slides[1].content, SlideContent::Design { design, step: 1, .. } if design.objects.len() == 2));
        assert_eq!((slides[1].notes.as_str(), slides[2].notes.as_str()), ("Pray first", ""));
    }

    #[test]
    fn a_slides_own_time_runs_once_it_is_fully_built() {
        let t = |s: &str, build| Obj { build, ..Obj::new(ObjKind::text(s, TextStyle::default()), PctRect::new(0.0, 0.0, 50.0, 20.0)) };
        let mut built = Design { objects: vec![t("title", 0), t("point", 1)], advance_ms: Some(5000), ..Default::default() };
        built.upgrade_builds();
        let plain = Design { advance_ms: Some(2500), ..Default::default() };
        let slides = crate::slides::design_slides(&[built, plain, Design::default()]);
        assert_eq!(slides.iter().map(|s| s.advance_ms).collect::<Vec<_>>(), [None, Some(5000), Some(2500), None]);
    }

    #[test]
    fn a_short_time_waits_for_the_last_steps_animations() {
        let t = |s: &str, build| Obj { build, ..Obj::new(ObjKind::text(s, TextStyle::default()), PctRect::new(0.0, 0.0, 50.0, 20.0)) };
        let mut d = Design { objects: vec![t("title", 0), t("point", 1)], advance_ms: Some(1000), ..Default::default() };
        d.upgrade_builds();
        d.anims[0].dur_ms = 4000;
        let slides = crate::slides::design_slides(std::slice::from_ref(&d));
        assert_eq!(slides[1].advance_ms, Some(4000), "the point is still coming in after 1 s");
        d.advance_ms = Some(6000);
        assert_eq!(crate::slides::design_slides(&[d])[1].advance_ms, Some(6000), "a longer time is kept");
        // A slide's first step comes in after its transition.
        let mut first = Design { objects: vec![t("title", 0)], advance_ms: Some(500), transition: Transition { kind: TransitionKind::Fade, ms: 800, ..Default::default() }, ..Default::default() };
        first.anims.push(Anim { dur_ms: 1000, ..Anim::new(first.objects[0].id, AnimKind::Entrance, Effect::Fly, Start::WithPrevious) });
        assert_eq!(first.steps(), 0);
        assert_eq!(crate::slides::design_slides(&[first])[0].advance_ms, Some(1800));
    }

    #[test]
    fn changing_a_live_slides_time_or_notes_keeps_it_on_screen() {
        let t = |s: &str| Obj::new(ObjKind::text(s, TextStyle::default()), PctRect::new(0.0, 0.0, 50.0, 20.0));
        let d = Design { objects: vec![t("Welcome")], notes: "Smile".into(), advance_ms: Some(5000), ..Default::default() };
        let old = crate::slides::design_slides(&[d.clone(), Design::default()]);
        let shown = |s: &crate::model::Slide| match &s.content { SlideContent::Design { design, .. } => design.clone(), _ => unreachable!() };
        assert_eq!((shown(&old[0]).advance_ms, shown(&old[0]).notes.as_str()), (None, ""), "they go on the slide, not in what the room draws");
        let new = crate::slides::design_slides(&[Design { notes: "Wave".into(), advance_ms: Some(8000), ..d }, Design::default()]);
        assert_eq!((new[0].advance_ms, new[0].notes.as_str()), (Some(8000), "Wave"));
        let decided = crate::sections::decide(&old, 0, &new, true, |i| crate::sections::map_position(&old, i, &new));
        assert_eq!(decided, crate::sections::Decision::NotesOnly, "taken in quietly, with the new time");
    }

    #[test]
    fn a_slides_time_is_saved_only_when_it_has_one_and_kept_under_an_hour() {
        let json = serde_json::to_value(Design::default()).unwrap();
        assert!(json.get("advance_ms").is_none(), "{json}");
        let d: Design = serde_json::from_str(r#"{"advance_ms":5000}"#).unwrap();
        assert_eq!(d.advance_ms, Some(5000));
        assert_eq!(serde_json::to_value(&d).unwrap()["advance_ms"], 5000);
        let mut long = Design { advance_ms: Some(u32::MAX), ..Default::default() };
        assert!(long.sanitise());
        assert_eq!(long.advance_ms, Some(crate::model::ADVANCE_MAX_MS));
    }
}
