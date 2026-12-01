//! A Keynote show (`model::Show`) as the app's designed slides, the same way a PowerPoint or LibreOffice file comes
//! in (`pptx_design`, `odp_design`): the same `Converted` result, pictures stored through the same `Put` (so they go
//! into the media library by their content's hash, once each), and every slide made safe by `Design::sanitise`.
//!
//! The show is put on the 16:9 slide as large as it fits (a 4:3 show sits in the middle). Each slide is its
//! background first, then its master's objects, then its own, so when a slide has more than the app's 60 objects
//! the cut falls on the slide's own topmost objects and they are counted. Words keep their looks; Keynote's font
//! names (PostScript names such as `ArialMT`) become family names, and a Mac-only font that this computer lacks
//! becomes a close one it has, so song slides keep roughly their width and wrapping. A box that grows with its words
//! is widened when a line no longer fits in the font used here, and words in columns become one box per column.
//!
//! What cannot be drawn yet (shapes other than rectangles, tables, charts, movies, and pictures in PDF, TIFF or
//! HEIC) becomes the shared grey box and is counted in `Converted::lost`, so the operator can choose Pictures.
use super::model::{self, Align, Color, Fill, Gradient, LineMode, Object, ObjectKind, Outline as KOutline, PictureFit, Show, Slide};
use super::{Media, ReadError};
use crate::design::{Design, Fit, HAlign, Look, Obj, ObjKind, Outline, Para, PctRect, Run, Shape, TextStyle, VAlign, MAX_OBJECTS, MAX_SLIDES, SIZE_MAX, SIZE_MIN};
use crate::import::pptx_design::{Converted, Put};
use crate::model::AssetId;
use std::collections::HashMap;
use std::io::{Read, Seek};
use std::path::Path;

/// The slide the objects are placed on, in 1080p pixels.
const W: f32 = 1920.0;
const H: f32 = 1080.0;
/// A decoded picture may be at most this wide or high, and use at most this much memory (a crafted file can claim
/// a picture of any size).
const MAX_SIDE: u32 = 16_384;
const MAX_ALLOC: u64 = 512 << 20;
/// The longer side of a drawn gradient, in pixels (it is stretched to its box; gradients scale without harm).
const GRADIENT_SIDE: f32 = 512.0;
/// A tile is drawn at least this many pixels each way, so a tiny tile cannot mean millions of copies.
const MIN_TILE: u32 = 16;
/// An underlined tab is a fill-in blank in Keynote; the app draws it as this many underlined no-break spaces.
const BLANK: &str = "\u{a0}\u{a0}\u{a0}\u{a0}\u{a0}\u{a0}\u{a0}\u{a0}";
/// Keynote's size for words that no style sizes, in points.
const DEFAULT_PT: f32 = 24.0;
/// The lines in one box and the runs in one line that `rich::sanitise` keeps. A box with more would lose all its
/// looks there (its words would no longer match), so the import joins the rest onto the last line or run first.
const MAX_LINES: usize = 500;
const MAX_LINE_RUNS: usize = 200;
/// Cropping a picture decodes all of it, so a crafted file that crops one huge picture thousands of slightly
/// different ways could keep the computer busy for hours. Past this many pixels decoded for crops in one import,
/// or this many different crops of one picture, a cropped picture is a grey box instead.
const MAX_DECODED_PX: u64 = 2_000_000_000;
const MAX_CROPS_PER_PICTURE: u32 = 16;
/// The space the renderer leaves between a text box's edge and its words, in 1080p pixels (`render::design`).
const TEXT_PAD: f32 = 16.0;
/// Characters measured in one import: past this, boxes are no longer widened (their words shrink instead).
const MAX_MEASURED: usize = 200_000;
/// One piece of words longer than this is not measured.
const MAX_MEASURED_PIECE: usize = 2_000;
/// A box that grows with its words is widened by at most this much to keep a line that would wrap on one line;
/// more is a paragraph Keynote wraps too. A line of one word, which would be cut, can widen it to the slide's width.
const MAX_WIDEN: f32 = 1.3;
/// What separates a list's number or bullet from its words, besides the space the app puts there: Keynote puts
/// the words at a tab stop, about three spaces on.
const LABEL_GAP: &str = "\u{2002}";

/// Reads the Keynote file at `path` and makes its shown slides designed slides.
pub fn read(path: &Path, put: Put) -> Result<Converted, ReadError> {
    read_cancellable(path, put, &|| false)
}

/// `read`, stopping soon after `cancelled` says so (the import job's Cancel): between slides, between objects and
/// before each picture is decoded. What was made by then is returned; the caller drops it.
pub fn read_cancellable(path: &Path, put: Put, cancelled: &dyn Fn() -> bool) -> Result<Converted, ReadError> {
    let (show, mut media) = super::read_path(path)?;
    Ok(convert(&show, &mut media, put, cancelled))
}

/// Each shown slide of `show` as a designed slide, its pictures read from `media` and stored through `put`.
pub fn convert<R: Read + Seek>(show: &Show, media: &mut Media<R>, put: Put, cancelled: &dyn Fn() -> bool) -> Converted {
    let mut files = |name: &str| media.bytes(name);
    // The fonts are set up only when a box needs measuring.
    let fonts: std::cell::RefCell<Option<crate::render::Fonts>> = std::cell::RefCell::new(None);
    let width = |family: &str, px: f32, bold: bool, italic: bool, text: &str| text_width(fonts.borrow_mut().get_or_insert_with(crate::render::Fonts::new), family, px, bold, italic, text);
    let type_ = Typeset { has: &crate::render::Fonts::installed_face, width: &width };
    convert_with(show, &mut files, put, &type_, cancelled)
}

/// What the import knows of this computer's fonts (tests say which fonts a computer has, and how wide words are).
pub(super) struct Typeset<'a> {
    /// Whether a family has a face of its own design, bold and italic as asked (`Fonts::installed_face`).
    pub has: &'a dyn Fn(&str, bool, bool) -> bool,
    /// How wide `text` is on one line in a family at a size in pixels, bold and italic as asked; `None` when it
    /// cannot be measured.
    pub width: &'a dyn Fn(&str, f32, bool, bool, &str) -> Option<f32>,
}

/// `convert`, with the package's `Data/` files read by `files` and this computer's fonts known by `type_`.
pub(super) fn convert_with(show: &Show, files: &mut dyn FnMut(&str) -> Option<Vec<u8>>, put: Put, type_: &Typeset, cancelled: &dyn Fn() -> bool) -> Converted {
    let mut cv = Conv {
        geo: Geo::of(show.size),
        files,
        put,
        has: type_.has,
        width: type_.width,
        cancelled,
        pictures: HashMap::new(),
        made: HashMap::new(),
        fonts: HashMap::new(),
        last: None,
        crops: HashMap::new(),
        decoded_px: 0,
        measured: 0,
    };
    let mut out = Converted { left_out: show.left_out, ..Converted::default() };
    for s in &show.slides {
        if cancelled() {
            break;
        }
        // An editable slide set holds MAX_SLIDES: count the rest for the job's note, but store nothing of theirs.
        if out.slides.len() >= MAX_SLIDES {
            out.left_out += 1;
            continue;
        }
        let (d, lost) = cv.slide(s);
        out.lost += lost;
        out.slides.push(d);
    }
    out
}

/// From the show's slide (points) to ours: scaled to fit 1920 x 1080 and centred.
#[derive(Clone, Copy)]
struct Geo {
    s: f32,
    ox: f32,
    oy: f32,
}

impl Geo {
    fn of(size: model::Size) -> Geo {
        let ok = |v: f32, d: f32| if v.is_finite() && v > 0.0 { v } else { d };
        let (w, h) = (ok(size.w, W), ok(size.h, H));
        let s = (W / w).min(H / h);
        Geo { s, ox: (W - w * s) / 2.0, oy: (H - h * s) / 2.0 }
    }

    fn pct(&self, r: model::Rect) -> PctRect {
        PctRect::new((self.ox + r.x * self.s) / W * 100.0, (self.oy + r.y * self.s) / H * 100.0, r.w * self.s / W * 100.0, r.h * self.s / H * 100.0)
    }

    /// Points as 1080p pixels.
    fn px(&self, pt: f32) -> f32 {
        pt * self.s
    }
}

/// A font as the app names it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Face {
    /// Empty: the theme's font.
    pub family: String,
    pub bold: bool,
    pub italic: bool,
}

/// What one slide has made so far.
#[derive(Default)]
struct Made {
    objs: Vec<Obj>,
    lost: usize,
}

/// Everything a show is converted with; pictures, gradients and fonts are worked out once per show.
struct Conv<'a> {
    geo: Geo,
    files: &'a mut dyn FnMut(&str) -> Option<Vec<u8>>,
    put: Put<'a>,
    has: &'a dyn Fn(&str, bool, bool) -> bool,
    width: &'a dyn Fn(&str, f32, bool, bool, &str) -> Option<f32>,
    /// The import job's Cancel.
    cancelled: &'a dyn Fn() -> bool,
    /// By file and crop (the four sides' bits): the stored picture, or `None` when it could not be.
    pictures: HashMap<(String, [u32; 4]), Option<AssetId>>,
    /// Drawn gradients and tiled backgrounds, by what they were drawn from.
    made: HashMap<String, Option<AssetId>>,
    /// By PostScript name, bold and italic.
    fonts: HashMap<(String, bool, bool), Face>,
    /// The picture last decoded for a crop, by file, so several crops of one picture read and decode it once.
    last: Option<(String, image::DynamicImage)>,
    /// How many different crops of each picture were made.
    crops: HashMap<String, u32>,
    /// Pixels decoded for crops so far in this import.
    decoded_px: u64,
    /// Characters measured so far in this import.
    measured: usize,
}

/// Where a group puts its children, on the slide in points: its box and its turn (degrees clockwise). A child's
/// box is measured from the group's top-left corner and turns with the group about the group's middle.
#[derive(Clone, Copy, Default)]
struct Frame {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    rot: f32,
}

impl Frame {
    /// A point in the group's own terms on the slide.
    fn point(&self, x: f32, y: f32) -> (f32, f32) {
        // Unturned (the slide itself, and most groups): only moved, so nothing changes by rounding.
        if self.rot == 0.0 {
            return (self.x + x, self.y + y);
        }
        let (dx, dy) = (x - self.w / 2.0, y - self.h / 2.0);
        let (sin, cos) = self.rot.to_radians().sin_cos();
        // Clockwise on a slide whose y runs down.
        (self.x + self.w / 2.0 + dx * cos - dy * sin, self.y + self.h / 2.0 + dx * sin + dy * cos)
    }

    /// A box in the group's own terms on the slide: its middle placed by `point`, its size kept (it is then
    /// turned by the group's turn as well as its own).
    fn place(&self, r: model::Rect) -> model::Rect {
        if self.rot == 0.0 {
            return model::Rect { x: r.x + self.x, y: r.y + self.y, ..r };
        }
        let (cx, cy) = self.point(r.x + r.w / 2.0, r.y + r.h / 2.0);
        model::Rect { x: cx - r.w / 2.0, y: cy - r.h / 2.0, ..r }
    }
}

impl Conv<'_> {
    /// One slide, and how many of its objects did not come over.
    fn slide(&mut self, s: &Slide) -> (Design, usize) {
        let mut made = Made::default();
        self.background(&mut made, s.background.as_ref());
        // The master's objects come first in `objects`, so the cut below falls on the slide's own top ones.
        for o in &s.objects {
            if (self.cancelled)() {
                break;
            }
            if made.objs.len() >= MAX_OBJECTS {
                made.lost += 1;
                continue;
            }
            self.object(&mut made, o, Frame::default(), 0);
        }
        let lost = made.lost + made.objs.len().saturating_sub(MAX_OBJECTS);
        let mut d = Design { objects: made.objs, notes: s.notes.clone(), ..Design::default() };
        d.sanitise();
        (d, lost)
    }

    /// What fills the slide behind everything; white when Keynote's default (as Keynote draws it).
    fn background(&mut self, made: &mut Made, fill: Option<&Fill>) {
        let full = PctRect::new(0.0, 0.0, 100.0, 100.0);
        let white = |made: &mut Made| {
            let mut o = Obj::new(ObjKind::Shape { shape: Shape::Rect }, full);
            o.look.fill = Some("#ffffff".into());
            made.objs.push(o);
        };
        match fill {
            None => white(made),
            Some(Fill::Color(c)) => {
                let mut o = Obj::new(ObjKind::Shape { shape: Shape::Rect }, full);
                o.look.fill = Some(css(*c));
                made.objs.push(o);
            }
            Some(Fill::Gradient(g)) => match self.gradient(g, W, H) {
                Some(asset) => made.objs.push(Obj::new(ObjKind::Picture { asset, fit: Fit::Stretch }, full)),
                None => white(made),
            },
            Some(Fill::Picture(p)) => {
                let asset = match (p.file.as_deref(), p.fit) {
                    (Some(f), PictureFit::Tile) => self.tiled(f),
                    (Some(f), _) => self.picture(f, None),
                    (None, _) => None,
                };
                match asset {
                    Some(asset) => made.objs.push(Obj::new(ObjKind::Picture { asset, fit: fit_of(p.fit) }, full)),
                    None => {
                        made.lost += 1;
                        white(made);
                    }
                }
            }
        }
    }

    /// One object, placed by `frame` (the group it is in, or the slide); a group's children come in one by one.
    fn object(&mut self, made: &mut Made, o: &Object, frame: Frame, depth: usize) {
        let rect = frame.place(o.rect);
        let rotation = o.rotation + frame.rot;
        match &o.kind {
            ObjectKind::Shape(sh) => self.shape(made, o, sh, rect, rotation),
            ObjectKind::Picture(p) => self.picture_obj(made, o, p, frame, rotation),
            ObjectKind::Line { from, to } => {
                let ((fx, fy), (tx, ty)) = (frame.point(from.x, from.y), frame.point(to.x, to.y));
                self.line(made, model::Point { x: fx, y: fy }, model::Point { x: tx, y: ty });
            }
            ObjectKind::Group(children) => {
                // The reader already stops groups at a safe depth; this is only a second guard.
                if depth >= 16 {
                    return;
                }
                // A mirrored group's children are placed and drawn unmirrored: not quite as in Keynote, so counted.
                if o.flip_h || o.flip_v {
                    made.lost += 1;
                }
                let inner = Frame { x: rect.x, y: rect.y, w: rect.w, h: rect.h, rot: rotation };
                for c in children {
                    if (self.cancelled)() {
                        return;
                    }
                    if made.objs.len() >= MAX_OBJECTS {
                        made.lost += 1;
                        continue;
                    }
                    self.object(made, c, inner, depth + 1);
                }
            }
            ObjectKind::Table => self.lost(made, rect, rotation, crate::import::strings::odp_table()),
            ObjectKind::Chart => self.lost(made, rect, rotation, crate::import::strings::odp_chart()),
            ObjectKind::Movie => self.lost(made, rect, rotation, crate::import::strings::odp_media()),
            ObjectKind::Other(_) => self.lost(made, rect, rotation, crate::import::strings::odp_object()),
        }
    }

    /// The grey box that marks something that could not come over, with `text` on it; counted.
    fn lost(&self, made: &mut Made, rect: model::Rect, rotation: f32, text: String) {
        made.lost += 1;
        // The same grey box as the PowerPoint and LibreOffice imports'.
        let style = TextStyle { size: 36.0, color: "#ffffff".into(), align: HAlign::Center, valign: VAlign::Middle, shrink: true, ..TextStyle::default() };
        let mut o = Obj::new(ObjKind::text(text, style), self.geo.pct(rect));
        o.rotation = rotation;
        o.look = Look { fill: Some("#4b5563".into()), outline: Some(Outline { color: "#9ca3af".into(), width: 3.0 }), ..Look::default() };
        made.objs.push(o);
    }

    /// A text box, placeholder or shape. Only a rectangle can be drawn as it is: any other outline with a fill
    /// becomes a grey box (filling its box would draw a coloured rectangle that is not there).
    fn shape(&mut self, made: &mut Made, o: &Object, sh: &model::Shape, rect: model::Rect, rotation: f32) {
        let words = self.words(sh);
        if sh.outline == KOutline::NotDrawable && sh.fill.is_some() {
            let label = words.as_ref().map(|(paras, _)| crate::design::rich::plain(paras)).filter(|t| !t.trim().is_empty()).unwrap_or_else(shape_label);
            return self.lost(made, rect, rotation, label);
        }
        let pct = self.geo.pct(rect);
        let fill = if sh.outline == KOutline::Rect { sh.fill.as_ref() } else { None };
        let mut look = Look::default();
        match fill {
            Some(Fill::Color(c)) => look.fill = Some(css(*c)),
            Some(Fill::Gradient(g)) => {
                let (w, h) = (self.geo.px(rect.w), self.geo.px(rect.h));
                match self.gradient(g, w, h) {
                    Some(asset) => made.objs.push(turned(Obj::new(ObjKind::Picture { asset, fit: Fit::Stretch }, pct), rotation, o)),
                    None => made.lost += 1,
                }
            }
            Some(Fill::Picture(p)) => match p.file.as_deref().and_then(|f| self.picture(f, None)) {
                Some(asset) => made.objs.push(turned(Obj::new(ObjKind::Picture { asset, fit: fit_of(p.fit) }, pct), rotation, o)),
                None => made.lost += 1,
            },
            None => {}
        }
        let Some((paras, mut style)) = words else {
            if look.fill.is_some() {
                made.objs.push(turned(Obj { look, ..Obj::new(ObjKind::Shape { shape: Shape::Rect }, pct) }, rotation, o));
            }
            return;
        };
        // Words are not mirrored: flipped top to bottom they are upside down, as in Keynote.
        let turn = if o.flip_v { rotation + 180.0 } else { rotation };
        // A box that grows with its words always holds them in Keynote; here the font can be wider, so its words
        // shrink rather than be cut (they are left as they are when they fit).
        let grows = sh.grows && !sh.shrink;
        style.shrink |= grows;
        let columns = usize::from(sh.columns.clamp(1, model::MAX_COLUMNS)).min(paras.len());
        if columns >= 2 {
            // The fill is behind all the columns.
            if look.fill.is_some() {
                made.objs.push(turned(Obj { look, ..Obj::new(ObjKind::Shape { shape: Shape::Rect }, pct) }, rotation, o));
            }
            for (r, part) in self.columns(rect, turn, sh.column_gap, paras, &style, columns) {
                let mut t = Obj::new(ObjKind::rich(part, style.clone()), self.geo.pct(r));
                t.rotation = turn;
                made.objs.push(t);
            }
            return;
        }
        let rect = if grows { self.widened(rect, turn, &paras, &style) } else { rect };
        let mut t = Obj { look, ..Obj::new(ObjKind::rich(paras, style), self.geo.pct(rect)) };
        t.rotation = turn;
        made.objs.push(t);
    }

    /// `rect` widened so the widest of `paras` fits on one line in the font used here, kept where its alignment
    /// holds it (its left edge, middle or right edge, along its own turn of `turn` degrees). Unchanged when every
    /// line fits, when the words cannot be measured, or when the widest line is a paragraph meant to wrap (more
    /// than `MAX_WIDEN` times as wide, with spaces to wrap at).
    fn widened(&mut self, rect: model::Rect, turn: f32, paras: &[Para], st: &TextStyle) -> model::Rect {
        let s = self.geo.s;
        let pad = TEXT_PAD / s;
        let (mut need, mut one_word) = (0.0f32, false);
        for p in paras {
            let Some(w) = self.para_width(p, st) else { return rect };
            let w = w / s;
            if w > need {
                need = w;
                one_word = !p.words().trim().contains(char::is_whitespace);
            }
        }
        // And a pixel of room, as the renderer allows.
        let want = need + 2.0 * pad + 1.0 / s;
        if !want.is_finite() || want <= rect.w || (!one_word && want > rect.w * MAX_WIDEN) {
            return rect;
        }
        let w = want.min(W / s);
        let x = match st.align {
            HAlign::Left => 0.0,
            HAlign::Center => (rect.w - w) / 2.0,
            HAlign::Right => rect.w - w,
        };
        part_of(rect, turn, x, w)
    }

    /// `paras` shared among up to `n` side-by-side boxes across `rect` (turned `turn` degrees), `gap` points
    /// between their words, filled as Keynote fills its columns: the first to the box's height, then the next.
    fn columns(&mut self, rect: model::Rect, turn: f32, gap: f32, paras: Vec<Para>, st: &TextStyle, n: usize) -> Vec<(model::Rect, Vec<Para>)> {
        let pad = TEXT_PAD / self.geo.s;
        // The renderer pads each box, so the boxes stand closer than Keynote's gap for their words to keep it.
        let gap = if gap.is_finite() { (gap - 2.0 * pad).max(0.0) } else { 0.0 };
        let w = ((rect.w - gap * (n - 1) as f32) / n as f32).max(1.0);
        let room = self.geo.px(w - 2.0 * pad).max(1.0);
        let heights: Vec<f32> = paras.iter().map(|p| self.para_height(p, st, room)).collect();
        let tall = self.geo.px(rect.h - 2.0 * pad).max(1.0);
        let mut parts = Vec::with_capacity(n);
        let mut rest = paras;
        for at in fill(&heights, n, tall).into_iter().rev() {
            parts.push(rest.split_off(at));
        }
        parts.push(rest);
        parts.reverse();
        parts
            .into_iter()
            .enumerate()
            .map(|(k, mut part)| {
                // A column starts at its top, without the space above its first paragraph.
                if k > 0
                    && let Some(p) = part.first_mut()
                {
                    p.before = 0.0;
                }
                (part_of(rect, turn, k as f32 * (w + gap), w), part)
            })
            .collect()
    }

    /// How wide `p` is on one line in the font used here, in 1080p pixels (its level's indent and its mark
    /// included); `None` when it cannot be measured, or past the measuring limit.
    fn para_width(&mut self, p: &Para, st: &TextStyle) -> Option<f32> {
        // As the renderer lays a paragraph out.
        let mut w = f32::from(p.level) * st.size * 0.9;
        let mark = (!p.bullet.is_empty()).then(|| (format!("{} ", p.bullet), p.runs.first().map_or_else(|| st.clone(), |r| r.style(st))));
        for (text, look) in mark.into_iter().chain(p.runs.iter().map(|r| (r.text.clone(), r.style(st)))) {
            if text.is_empty() {
                continue;
            }
            let n = text.chars().count();
            if self.measured + n > MAX_MEASURED {
                return None;
            }
            self.measured += n;
            w += (self.width)(&look.font, look.size, look.bold, look.italic, &text)?;
        }
        Some(w)
    }

    /// About how tall `p` is laid out `room` pixels wide: its lines (from its width, measured or guessed at half
    /// its size a character) and the space around it.
    fn para_height(&mut self, p: &Para, st: &TextStyle, room: f32) -> f32 {
        let size = p.runs.first().map_or(st.size, |r| r.style(st).size);
        let wide = self.para_width(p, st).unwrap_or_else(|| p.line_text().chars().count() as f32 * size * 0.5);
        let lines = (wide / room.max(1.0)).ceil().clamp(1.0, 1_000.0);
        lines * size * 1.2 * p.line.unwrap_or(1.0) + p.before + p.after
    }

    /// A picture, cut to its crop (Keynote's mask) when it has one. A missing file, or one in a format the app
    /// cannot draw (PDF, TIFF, HEIC), is a grey box.
    /// The crop is in the same terms as the picture's box (the group's), so it is cut there and the part shown is
    /// placed by `frame`.
    fn picture_obj(&mut self, made: &mut Made, o: &Object, p: &model::Picture, frame: Frame, rotation: f32) {
        let (shown, sides) = match p.crop {
            Some(c) => match cut(o.rect, c) {
                Some(x) => x,
                // The crop shows nothing of the picture.
                None => return,
            },
            None => (o.rect, None),
        };
        let shown = frame.place(shown);
        let Some(asset) = p.file.as_deref().and_then(|f| self.picture(f, sides)) else {
            return self.lost(made, shown, rotation, crate::import::strings::odp_picture());
        };
        made.objs.push(turned(Obj::new(ObjKind::Picture { asset, fit: Fit::Stretch }, self.geo.pct(shown)), rotation, o));
    }

    /// A straight line from `from` to `to`. Its stroke is not read, so it is drawn thin and black, and counted as
    /// not quite converted.
    fn line(&mut self, made: &mut Made, from: model::Point, to: model::Point) {
        made.lost += 1;
        let (a, b) = (self.geo.pct(model::Rect { x: from.x, y: from.y, w: 0.0, h: 0.0 }), self.geo.pct(model::Rect { x: to.x, y: to.y, w: 0.0, h: 0.0 }));
        let (mut x, mut y) = (a.x.min(b.x), a.y.min(b.y));
        let (mut w, mut h) = ((a.x - b.x).abs(), (a.y - b.y).abs());
        // A flat or upright line still needs a box: 1 % across, the line through its middle.
        let at = |v: f32, lo: f32, size: f32| if size > 0.0 { (v - lo) / size } else { 0.5 };
        if w < 1.0 {
            x -= (1.0 - w) / 2.0;
            w = 1.0;
        }
        if h < 1.0 {
            y -= (1.0 - h) / 2.0;
            h = 1.0;
        }
        let points = vec![(at(a.x, x, w), at(a.y, y, h)), (at(b.x, x, w), at(b.y, y, h))];
        let width = self.geo.px(2.0).max(1.0);
        made.objs.push(Obj::new(ObjKind::Path { points, width, color: "#000000".into() }, PctRect::new(x, y, w, h)));
    }

    /// A box's words: their paragraphs and the box's look; `None` when there are none to show.
    fn words(&mut self, sh: &model::Shape) -> Option<(Vec<Para>, TextStyle)> {
        let mut lines: Vec<(Para, Vec<(String, Look_)>)> = Vec::new();
        let mut tally: Vec<(usize, Look_)> = Vec::new();
        for p in &sh.paras {
            let mut runs: Vec<(String, Look_)> = Vec::new();
            let mut cut: Vec<Vec<(String, Look_)>> = Vec::new();
            for r in &p.runs {
                let look = self.look(&r.style);
                let text = if look.underline { r.text.replace('\t', BLANK) } else { r.text.clone() };
                count(&mut tally, text.chars().filter(|c| !c.is_whitespace()).count(), &look);
                // A line break inside a paragraph starts another of ours (the app's runs hold no line breaks).
                for (k, piece) in text.split('\n').enumerate() {
                    if k > 0 {
                        cut.push(std::mem::take(&mut runs));
                    }
                    if !piece.is_empty() {
                        runs.push((piece.to_string(), look.clone()));
                    }
                }
            }
            cut.push(runs);
            let size = p.runs.first().and_then(|r| r.style.size).unwrap_or(DEFAULT_PT);
            let last = cut.len() - 1;
            for (k, runs) in cut.into_iter().enumerate() {
                let para = Para {
                    runs: Vec::new(),
                    align: Some(halign(p.align)),
                    line: line_of(p.line, size),
                    before: if k == 0 { self.geo.px(p.before) } else { 0.0 },
                    after: if k == last { self.geo.px(p.after) } else { 0.0 },
                    level: p.level.min(8),
                    bullet: if k == 0 { p.bullet.as_deref().map(label).unwrap_or_default() } else { String::new() },
                    hidden: false,
                };
                lines.push((para, runs));
            }
        }
        // Empty lines at either end go (the words' box stays where it is), as in the PowerPoint import.
        let shows = |(p, runs): &(Para, Vec<(String, Look_)>)| !p.bullet.is_empty() || runs.iter().any(|(t, l)| l.underline || !t.trim().is_empty());
        let lead = lines.iter().take_while(|l| !shows(l)).count();
        lines.drain(..lead);
        while lines.last().is_some_and(|l| !shows(l)) {
            lines.pop();
        }
        if lines.is_empty() {
            return None;
        }
        // Lines past what a box keeps join the last kept one, a space between, so no words are lost (their bullets
        // and spacing are).
        if lines.len() > MAX_LINES {
            let extra: Vec<_> = lines.drain(MAX_LINES..).collect();
            if let Some((_, last)) = lines.last_mut() {
                for (_, runs) in extra.into_iter().filter(|(_, r)| !r.is_empty()) {
                    if let Some((t, _)) = last.last_mut() {
                        t.push(' ');
                    }
                    last.extend(runs);
                }
            }
        }
        // The box takes the look of most of its words (the first such on a tie); runs keep only what differs.
        let most = tally.iter().map(|(n, _)| *n).max().unwrap_or(0);
        let box_look = tally.into_iter().find(|(n, _)| *n == most).map(|(_, l)| l).unwrap_or_else(|| self.look(&model::CharStyle::default()));
        let align = lines.first().and_then(|(p, _)| p.align).unwrap_or(HAlign::Left);
        let style = TextStyle {
            font: box_look.font.clone(),
            size: box_look.size,
            color: box_look.color.clone(),
            bold: box_look.bold,
            italic: box_look.italic,
            underline: box_look.underline,
            strike: box_look.strike,
            align,
            valign: match sh.valign {
                model::VAlign::Top => VAlign::Top,
                model::VAlign::Middle => VAlign::Middle,
                model::VAlign::Bottom => VAlign::Bottom,
            },
            shrink: sh.shrink,
            line: 1.0,
        };
        let paras: Vec<Para> = lines
            .into_iter()
            .map(|(mut p, runs)| {
                p.runs = fit_runs(runs).into_iter().map(|(text, l)| l.run(text, &style)).collect();
                if p.align == Some(style.align) {
                    p.align = None;
                }
                p
            })
            .collect();
        Some((paras, style))
    }

    /// A run's look in the app's terms: its font mapped, its size in pixels, its colour as CSS.
    fn look(&mut self, c: &model::CharStyle) -> Look_ {
        let face = match c.font.as_deref() {
            Some(f) => self.face(f, c.bold, c.italic),
            None => Face { family: String::new(), bold: c.bold, italic: c.italic },
        };
        Look_ {
            font: face.family,
            size: self.geo.px(c.size.unwrap_or(DEFAULT_PT)).clamp(SIZE_MIN, SIZE_MAX),
            color: css(c.color.unwrap_or(Color { r: 0, g: 0, b: 0, a: 255 })),
            bold: face.bold,
            italic: face.italic,
            underline: c.underline,
            strike: c.strike,
        }
    }

    /// A PostScript font name, as bold and italic as asked, as a face this computer has; worked out once each.
    fn face(&mut self, ps: &str, bold: bool, italic: bool) -> Face {
        let key = (ps.to_string(), bold, italic);
        if let Some(f) = self.fonts.get(&key) {
            return f.clone();
        }
        let f = face(ps, bold, italic, self.has);
        if self.fonts.len() < 1_000 {
            self.fonts.insert(key, f.clone());
        }
        f
    }

    /// The picture `Data/<file>` in the store, cut to `sides` (fractions off left, top, right, bottom) when given.
    /// `None` when it is missing or not a picture the app can draw.
    fn picture(&mut self, file: &str, sides: Option<[f32; 4]>) -> Option<AssetId> {
        // Crops a thousandth apart look the same, so they share one stored picture.
        let sides = sides.map(|s| s.map(|v| (v * 1000.0).round() / 1000.0));
        let key = (file.to_string(), sides.unwrap_or_default().map(f32::to_bits));
        if let Some(found) = self.pictures.get(&key) {
            return found.clone();
        }
        let asset = self.store_picture(file, sides);
        // Nothing is kept once cancelled: the grey box it made instead is not what the picture is.
        if !(self.cancelled)() {
            self.pictures.insert(key, asset.clone());
        }
        asset
    }

    fn store_picture(&mut self, file: &str, sides: Option<[f32; 4]>) -> Option<AssetId> {
        if (self.cancelled)() {
            return None;
        }
        if let Some(sides) = sides.filter(|s| s.iter().any(|v| *v > 0.0)) {
            let part = self.crop(file, sides)?;
            return png(&part).and_then(|p| (self.put)(&p, "png"));
        }
        let bytes = (self.files)(file)?;
        // The bytes say what it is; the name's extension is not trusted.
        let ext = drawable_ext(&bytes)?;
        (self.put)(&bytes, ext)
    }

    /// The part of `Data/<file>` that `sides` leave (fractions off left, top, right, bottom). The picture is
    /// decoded once for all its crops in a row; `None` when it cannot be, or past the limits on crops.
    fn crop(&mut self, file: &str, [l, t, r, b]: [f32; 4]) -> Option<image::DynamicImage> {
        let made = self.crops.entry(file.to_string()).or_insert(0);
        if *made >= MAX_CROPS_PER_PICTURE {
            return None;
        }
        *made += 1;
        if self.last.as_ref().is_none_or(|(name, _)| name != file) {
            self.last = None;
            let bytes = (self.files)(file)?;
            drawable_ext(&bytes)?;
            // Counted from the header before decoding, so a picture that fails to decode still counts.
            let (w, h) = image::ImageReader::new(std::io::Cursor::new(&bytes)).with_guessed_format().ok()?.into_dimensions().ok()?;
            let px = u64::from(w) * u64::from(h);
            if self.decoded_px.saturating_add(px) > MAX_DECODED_PX || (self.cancelled)() {
                return None;
            }
            self.decoded_px += px;
            self.last = Some((file.to_string(), decode(&bytes)?));
        }
        let (_, img) = self.last.as_ref()?;
        let (w, h) = (img.width() as f32, img.height() as f32);
        let (x0, y0) = ((w * l).round().min(w - 1.0).max(0.0), (h * t).round().min(h - 1.0).max(0.0));
        let (x1, y1) = ((w * (1.0 - r)).round().max(x0 + 1.0), (h * (1.0 - b)).round().max(y0 + 1.0));
        Some(img.crop_imm(x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32))
    }

    /// A gradient drawn as a picture of a box `w` x `h` pixels (its shape; the picture is stretched to the box).
    fn gradient(&mut self, g: &Gradient, w: f32, h: f32) -> Option<AssetId> {
        let k = GRADIENT_SIDE / w.max(h).max(1.0);
        let (pw, ph) = (((w * k).round() as u32).clamp(1, 512), ((h * k).round() as u32).clamp(1, 512));
        let key = format!("gradient {g:?} {pw}x{ph}");
        if let Some(found) = self.made.get(&key) {
            return found.clone();
        }
        let asset = draw_gradient(g, pw, ph).and_then(|p| (self.put)(&p, "png"));
        self.made.insert(key, asset.clone());
        asset
    }

    /// A picture repeated at its own size (one point a pixel, as Keynote) across the whole slide.
    fn tiled(&mut self, file: &str) -> Option<AssetId> {
        let key = format!("tile {file}");
        if let Some(found) = self.made.get(&key) {
            return found.clone();
        }
        if (self.cancelled)() {
            return None;
        }
        let s = self.geo.s;
        let asset = (self.files)(file).filter(|b| drawable_ext(b).is_some()).and_then(|b| decode(&b)).and_then(|img| draw_tiles(&img, s)).and_then(|(bytes, ext)| (self.put)(&bytes, ext));
        self.made.insert(key, asset.clone());
        asset
    }
}

/// What the grey box of a shape that could not be drawn says when it has no words.
fn shape_label() -> String {
    crate::tr!("Shape")
}

/// `o` turned and mirrored like the Keynote object it came from.
fn turned(mut o: Obj, rotation: f32, from: &Object) -> Obj {
    o.rotation = rotation;
    (o.flip_h, o.flip_v) = (from.flip_h, from.flip_v);
    o
}

/// A run's look, as the app keeps it; the box's look is the one most of its words have.
#[derive(Clone, Debug, PartialEq)]
struct Look_ {
    font: String,
    size: f32,
    color: String,
    bold: bool,
    italic: bool,
    underline: bool,
    strike: bool,
}

impl Look_ {
    /// `text` in this look, keeping only what differs from the box's `style`.
    fn run(self, text: String, style: &TextStyle) -> Run {
        let mut r = Run {
            text,
            font: Some(self.font),
            size: Some(self.size),
            color: Some(self.color),
            bold: Some(self.bold),
            italic: Some(self.italic),
            underline: Some(self.underline),
            strike: Some(self.strike),
        };
        r.simplify(style);
        r
    }
}

/// A line's runs with neighbours of the same look joined, and at most `MAX_LINE_RUNS` of them: the words of any
/// past that join the last one and take its look, so none are lost.
fn fit_runs(runs: Vec<(String, Look_)>) -> Vec<(String, Look_)> {
    let mut out: Vec<(String, Look_)> = Vec::new();
    for (text, look) in runs {
        let full = out.len() >= MAX_LINE_RUNS;
        match out.last_mut() {
            Some((t, l)) if full || *l == look => t.push_str(&text),
            _ => out.push((text, look)),
        }
    }
    out
}

fn count(tally: &mut Vec<(usize, Look_)>, n: usize, look: &Look_) {
    if let Some((m, _)) = tally.iter_mut().find(|(_, l)| l == look) {
        *m += n;
    } else if tally.len() < 500 {
        // A box has at most a few hundred looks; past that the rest only stop counting.
        tally.push((n, look.clone()));
    }
}

fn halign(a: Align) -> HAlign {
    match a {
        Align::Center => HAlign::Center,
        Align::Right => HAlign::Right,
        // The app has no justified text; left is closest.
        Align::Left | Align::Justify => HAlign::Left,
    }
}

/// Keynote's line spacing as times single spacing (`None` for single). Point amounts are measured against the
/// paragraph's first words (`size` points; a line is about 1.2 times its size).
fn line_of(l: Option<model::LineSpacing>, size: f32) -> Option<f32> {
    let l = l?;
    let single = (size * 1.2).max(1.0);
    let v = match l.mode {
        LineMode::Relative => l.amount,
        LineMode::AtLeast | LineMode::Exactly | LineMode::AtMost => l.amount / single,
        LineMode::Between => 1.0 + l.amount / single,
    };
    Some(v).filter(|v| v.is_finite() && (v - 1.0).abs() > 0.01).map(|v| v.clamp(0.5, 5.0))
}

fn fit_of(f: PictureFit) -> Fit {
    match f {
        PictureFit::Stretch => Fit::Stretch,
        PictureFit::Fit => Fit::Fit,
        // At its own size, tiled (when it could not be drawn as tiles) or to cover: cover is closest.
        PictureFit::Natural | PictureFit::Tile | PictureFit::Fill => Fit::Fill,
    }
}

/// `#rrggbb`, or `#rrggbbaa` when not opaque (as the PowerPoint import).
fn css(c: Color) -> String {
    if c.a == 255 { format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b) } else { format!("#{:02x}{:02x}{:02x}{:02x}", c.r, c.g, c.b, c.a) }
}

/// The part of a picture at `pic` that its crop `c` shows: that box, and the fractions cut off each side (left,
/// top, right, bottom; `None` when nothing is cut). `None` when nothing shows.
fn cut(pic: model::Rect, c: model::Rect) -> Option<(model::Rect, Option<[f32; 4]>)> {
    if pic.w <= 0.0 || pic.h <= 0.0 {
        return None;
    }
    let (x0, y0) = (c.x.max(pic.x), c.y.max(pic.y));
    let (x1, y1) = ((c.x + c.w).min(pic.x + pic.w), (c.y + c.h).min(pic.y + pic.h));
    if x1 - x0 <= 0.0 || y1 - y0 <= 0.0 {
        return None;
    }
    let sides = [(x0 - pic.x) / pic.w, (y0 - pic.y) / pic.h, (pic.x + pic.w - x1) / pic.w, (pic.y + pic.h - y1) / pic.h].map(|v| v.clamp(0.0, 1.0));
    let sides = Some(sides).filter(|s| s.iter().any(|v| *v > 0.0005));
    Some((model::Rect { x: x0, y: y0, w: x1 - x0, h: y1 - y0 }, sides))
}

/// The extension a picture's bytes are stored with, when the app can draw them (PNG, JPEG, GIF, WebP, BMP).
/// `None` for anything else: PDF, TIFF and HEIC pictures have no converter here.
fn drawable_ext(bytes: &[u8]) -> Option<&'static str> {
    use image::ImageFormat as F;
    match image::guess_format(bytes).ok()? {
        F::Png => Some("png"),
        F::Jpeg => Some("jpg"),
        F::Gif => Some("gif"),
        F::WebP => Some("webp"),
        F::Bmp => Some("bmp"),
        _ => None,
    }
}

/// A picture decoded within limits, so a crafted header cannot ask for gigabytes.
fn decode(bytes: &[u8]) -> Option<image::DynamicImage> {
    let mut r = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(MAX_ALLOC);
    r.limits(limits);
    r.decode().ok()
}

fn png(img: &image::DynamicImage) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).ok()?;
    Some(out)
}

/// A gradient as a PNG `w` x `h`. A linear one runs along its angle (0: left to right, 270: top to bottom, the
/// first stop at the start); a radial one in a circle from its centre out to its radius (a share of the picture's
/// diagonal), by default from the middle out to the corners.
fn draw_gradient(g: &Gradient, w: u32, h: u32) -> Option<Vec<u8>> {
    let mut stops: Vec<model::Stop> = g.stops.iter().copied().filter(|s| s.at.is_finite()).take(64).collect();
    stops.sort_by(|a, b| a.at.total_cmp(&b.at));
    let first = *stops.first()?;
    let (sin, cos) = g.angle.to_radians().sin_cos();
    let (dx, dy) = (cos, -sin);
    let (fw, fh) = (w as f32, h as f32);
    let half = ((fw * dx).abs() + (fh * dy).abs()).max(1.0) / 2.0;
    let (cx, cy) = g.centre.filter(|(x, y)| x.is_finite() && y.is_finite()).map_or((0.5, 0.5), |(x, y)| (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0)));
    let (cx, cy) = (cx * fw, cy * fh);
    let reach = g.radius.filter(|r| r.is_finite()).map_or(0.5, |r| r.clamp(0.01, 2.0)) * (fw * fw + fh * fh).sqrt().max(1.0);
    let img = image::RgbaImage::from_fn(w, h, |x, y| {
        let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
        let t = if g.radial {
            ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() / reach
        } else {
            let (px, py) = (x - fw / 2.0, y - fh / 2.0);
            ((px * dx + py * dy) / half + 1.0) / 2.0
        };
        let c = color_at(&stops, first, t.clamp(0.0, 1.0));
        image::Rgba([c.r, c.g, c.b, c.a])
    });
    png(&image::DynamicImage::ImageRgba8(img))
}

/// The colour `t` of the way along sorted `stops`.
fn color_at(stops: &[model::Stop], first: model::Stop, t: f32) -> Color {
    let mut prev = first;
    for s in stops {
        if t <= s.at {
            let span = s.at - prev.at;
            let k = if span > 0.0 { (t - prev.at) / span } else { 1.0 };
            let mix = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * k).round().clamp(0.0, 255.0) as u8;
            return Color { r: mix(prev.color.r, s.color.r), g: mix(prev.color.g, s.color.g), b: mix(prev.color.b, s.color.b), a: mix(prev.color.a, s.color.a) };
        }
        prev = *s;
    }
    prev.color
}

/// `img` repeated across a 1920 x 1080 slide, each copy its own size in points times `s` pixels; a JPEG when it
/// has no see-through parts (much smaller), else a PNG.
fn draw_tiles(img: &image::DynamicImage, s: f32) -> Option<(Vec<u8>, &'static str)> {
    let tile = |v: u32| ((v as f32 * s).round() as u32).clamp(MIN_TILE, W as u32);
    let (tw, th) = (tile(img.width()), tile(img.height()));
    let one = image::imageops::resize(&img.to_rgba8(), tw, th, image::imageops::FilterType::Triangle);
    let mut sheet = image::RgbaImage::new(W as u32, H as u32);
    for y in (0..H as u32).step_by(th as usize) {
        for x in (0..W as u32).step_by(tw as usize) {
            image::imageops::replace(&mut sheet, &one, i64::from(x), i64::from(y));
        }
    }
    let mut out = Vec::new();
    if img.color().has_alpha() {
        image::DynamicImage::ImageRgba8(sheet).write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).ok()?;
        return Some((out, "png"));
    }
    let rgb = image::DynamicImage::ImageRgba8(sheet).to_rgb8();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 90).encode_image(&rgb).ok()?;
    Some((out, "jpg"))
}

/// A list's mark with Keynote's gap after it (`LABEL_GAP`); a mark that ends in a space already keeps it.
fn label(mark: &str) -> String {
    if mark.is_empty() || mark.ends_with(char::is_whitespace) { mark.to_string() } else { format!("{mark}{LABEL_GAP}") }
}

/// The part of `r` (turned `turn` degrees about its middle) that is `w` wide from `x` along its own width, the
/// same height: placed where it is on the turned box, so it turns about its own middle to the same spot.
fn part_of(r: model::Rect, turn: f32, x: f32, w: f32) -> model::Rect {
    if turn.rem_euclid(360.0) == 0.0 {
        return model::Rect { x: r.x + x, w, ..r };
    }
    let off = x + w / 2.0 - r.w / 2.0;
    let (sin, cos) = turn.to_radians().sin_cos();
    // Clockwise on a slide whose y runs down.
    let (cx, cy) = (r.x + r.w / 2.0 + off * cos, r.y + r.h / 2.0 + off * sin);
    model::Rect { x: cx - w / 2.0, y: cy - r.h / 2.0, w, h: r.h }
}

/// Where each column after the first starts among paragraphs `heights` tall, in a box `tall` high with up to
/// `n` columns: as Keynote fills them, a column takes paragraphs until the next would not fit, then the next column
/// starts (with at least one paragraph each). The last column takes whatever is left, and words that fit in fewer
/// columns leave the others empty.
fn fill(heights: &[f32], n: usize, tall: f32) -> Vec<usize> {
    let tall = if tall.is_finite() { tall.max(1.0) } else { 1.0 };
    let mut cuts = Vec::new();
    let mut used = 0.0f32;
    for (i, h) in heights.iter().enumerate() {
        let h = if h.is_finite() { h.max(0.0) } else { 0.0 };
        let starts_column = cuts.last().copied().unwrap_or(0) == i;
        if !starts_column && used + h > tall && cuts.len() + 1 < n {
            cuts.push(i);
            used = 0.0;
        }
        used += h;
    }
    cuts
}

/// How wide `text` is on one line in `family` at `px` pixels, by the renderer's own text layout (the bundled font
/// when the family is not installed, as the renderer draws it). `None` for the theme's font (no family) and for
/// text too long to measure.
fn text_width(fonts: &mut crate::render::Fonts, family: &str, px: f32, bold: bool, italic: bool, text: &str) -> Option<f32> {
    use cosmic_text::{Attrs, Buffer, Family, Metrics, Shaping, Style, Weight, Wrap};
    if family.trim().is_empty() || text.len() > MAX_MEASURED_PIECE || !px.is_finite() {
        return None;
    }
    let px = px.clamp(SIZE_MIN, SIZE_MAX);
    let family = if fonts.has_family(family) { family } else { crate::render::layout::BUNDLED_FAMILY };
    let attrs = Attrs::new().family(Family::Name(family)).weight(if bold { Weight::BOLD } else { Weight::NORMAL }).style(if italic { Style::Italic } else { Style::Normal });
    let mut b = Buffer::new(&mut fonts.sys, Metrics::new(px, px * 1.2));
    b.set_wrap(Wrap::None);
    b.set_text(text, &attrs, Shaping::Advanced, None);
    b.shape_until_scroll(&mut fonts.sys, false);
    Some(crate::render::layout::max_line_width(&b))
}

/// Exact PostScript names whose family the general rule (`split`) would get wrong: `(name, family, bold, italic)`.
/// The most common Keynote font, `ArialMT`, is one of them.
const NAMES: &[(&str, &str, bool, bool)] = &[
    ("ArialMT", "Arial", false, false),
    ("Arial-BoldMT", "Arial", true, false),
    ("Arial-ItalicMT", "Arial", false, true),
    ("Arial-BoldItalicMT", "Arial", true, true),
    ("ArialRoundedMTBold", "Arial Rounded MT Bold", false, false),
    ("ArialNarrow", "Arial Narrow", false, false),
    ("ArialNarrow-Bold", "Arial Narrow", true, false),
    ("TimesNewRomanPSMT", "Times New Roman", false, false),
    ("TimesNewRomanPS-BoldMT", "Times New Roman", true, false),
    ("TimesNewRomanPS-ItalicMT", "Times New Roman", false, true),
    ("TimesNewRomanPS-BoldItalicMT", "Times New Roman", true, true),
    ("CourierNewPSMT", "Courier New", false, false),
    ("CourierNewPS-BoldMT", "Courier New", true, false),
    ("CourierNewPS-ItalicMT", "Courier New", false, true),
    ("CourierNewPS-BoldItalicMT", "Courier New", true, true),
    ("TrebuchetMS", "Trebuchet MS", false, false),
    ("TrebuchetMS-Bold", "Trebuchet MS", true, false),
    ("TrebuchetMS-Italic", "Trebuchet MS", false, true),
    ("Trebuchet-BoldItalic", "Trebuchet MS", true, true),
    ("ComicSansMS", "Comic Sans MS", false, false),
    ("ComicSansMS-Bold", "Comic Sans MS", true, false),
    ("BradleyHandITCTT-Bold", "Bradley Hand", true, false),
    ("Calibri-Light", "Calibri Light", false, false),
    ("Calibri-LightItalic", "Calibri Light", false, true),
    ("MarkerFelt-Thin", "Marker Felt", false, false),
    ("MarkerFelt-Wide", "Marker Felt", true, false),
    ("SegoeUI", "Segoe UI", false, false),
    ("GillSans", "Gill Sans", false, false),
    ("GillSansMT", "Gill Sans MT", false, false),
    ("Palatino-Roman", "Palatino", false, false),
    ("LucidaGrande", "Lucida Grande", false, false),
];

/// Families of Mac fonts, and what stands in for each where it is not installed (first one found). Hand-lettered
/// fonts become a hand-lettered one, so song slides keep their feel and roughly their width.
const STAND_INS: &[(&str, &[&str])] = &[
    ("Helvetica", &["Arial", "Liberation Sans"]),
    ("Helvetica Neue", &["Helvetica", "Arial", "Liberation Sans"]),
    ("Chalkduster", &["Segoe Print", "Comic Sans MS"]),
    ("Noteworthy", &["Segoe Print", "Comic Sans MS"]),
    ("Marker Felt", &["Segoe Print", "Comic Sans MS"]),
    ("Chalkboard", &["Comic Sans MS", "Segoe Print"]),
    ("Chalkboard SE", &["Comic Sans MS", "Segoe Print"]),
    ("Bradley Hand", &["Bradley Hand ITC", "Segoe Script", "Segoe Print", "Comic Sans MS"]),
    ("American Typewriter", &["Rockwell", "Courier New"]),
    ("Herculanum", &["Papyrus", "Georgia"]),
    ("Arial Rounded MT Bold", &["Arial"]),
    ("Calibri", &["Carlito", "Arial"]),
    ("Calibri Light", &["Calibri", "Carlito", "Arial"]),
    ("Avenir", &["Segoe UI", "Arial"]),
    ("Avenir Next", &["Segoe UI", "Arial"]),
    ("Avenir Next Condensed", &["Arial Narrow", "Arial"]),
    ("Futura", &["Century Gothic", "Arial"]),
    ("Gill Sans", &["Gill Sans MT", "Arial"]),
    ("Optima", &["Candara", "Arial"]),
    ("Lucida Grande", &["Segoe UI", "Arial"]),
    ("Geneva", &["Verdana", "Arial"]),
    ("Times", &["Times New Roman", "Liberation Serif"]),
    ("Palatino", &["Palatino Linotype", "Georgia"]),
    ("Baskerville", &["Baskerville Old Face", "Georgia"]),
    ("Hoefler Text", &["Georgia", "Times New Roman"]),
    ("Didot", &["Bodoni MT", "Georgia"]),
    ("Big Caslon", &["Georgia", "Times New Roman"]),
    ("Menlo", &["Consolas", "Courier New"]),
    ("Monaco", &["Consolas", "Courier New"]),
    ("Courier", &["Courier New", "Liberation Mono"]),
    ("Copperplate", &["Copperplate Gothic Bold", "Georgia"]),
];

/// A PostScript font name (its words `bold` and `italic` besides what the name says) as the family and faces the
/// app draws it with, on a computer whose faces `has` knows (family, bold, italic): first the table of names a
/// rule gets wrong, then the rule. The family is kept when this computer has it; else, for a Mac font, the first
/// stand-in it has. One that lacks the bold (or italic) face asked for is used without it, so the words keep the
/// family's look rather than falling back to the system's font. When none is installed the name stays, so it
/// shows right on a Mac and the missing font is reported as usual.
pub(super) fn face(ps: &str, bold: bool, italic: bool, has: &dyn Fn(&str, bool, bool) -> bool) -> Face {
    let ps = ps.trim();
    // Apple's interface fonts (".SFNS-Regular", ".AppleSystemUIFont") have no name to ask for: the theme's font.
    if ps.is_empty() || ps.starts_with('.') {
        return Face { family: String::new(), bold, italic };
    }
    let mut f = NAMES.iter().find(|(n, ..)| n.eq_ignore_ascii_case(ps)).map(|(_, family, bold, italic)| Face { family: family.to_string(), bold: *bold, italic: *italic }).unwrap_or_else(|| split(ps));
    (f.bold, f.italic) = (f.bold || bold, f.italic || italic);
    let others = STAND_INS.iter().find(|(n, _)| n.eq_ignore_ascii_case(&f.family)).map_or(&[][..], |(_, o)| *o);
    let mut faces: Vec<(bool, bool)> = Vec::with_capacity(4);
    for look in [(f.bold, f.italic), (false, f.italic), (f.bold, false), (false, false)] {
        if !faces.contains(&look) {
            faces.push(look);
        }
    }
    // The family, then each stand-in: the first that has the face as asked, else plainer (a look-alike in plain
    // type is closer than another font in bold).
    let found = std::iter::once(f.family.as_str()).chain(others.iter().copied()).find_map(|n| faces.iter().find(|(b, i)| has(n, *b, *i)).map(|(b, i)| (n, *b, *i)));
    if let Some((family, bold, italic)) = found {
        f = Face { family: family.to_string(), bold, italic };
    }
    f
}

/// The general rule: the family before the last `-` with spaces between its words (`HelveticaNeue` →
/// "Helvetica Neue"), Apple and Monotype's `MT`/`PSMT` endings dropped, and bold or italic read from the style
/// after it (`-BoldItalic`, `-Semibold`, `-Oblique`). Weights the app has no face for (light, medium) are plain.
fn split(ps: &str) -> Face {
    let (base, style) = ps.rsplit_once('-').unwrap_or((ps, ""));
    let style = style.to_ascii_lowercase();
    let bold = ["bold", "semibold", "demi", "heavy", "black"].iter().any(|w| style.contains(w));
    let italic = style.contains("italic") || style.contains("oblique");
    let mut base = base;
    for end in ["PSMT", "MT", "PS"] {
        if base.len() > end.len() + 1 && base.ends_with(end) {
            base = &base[..base.len() - end.len()];
            break;
        }
    }
    let mut family = String::new();
    let mut prev: Option<char> = None;
    for c in base.chars() {
        if c.is_uppercase() && prev.is_some_and(|p| p.is_lowercase()) {
            family.push(' ');
        }
        family.push(c);
        prev = Some(c);
    }
    Face { family, bold, italic }
}

#[cfg(test)]
#[path = "design_tests.rs"]
mod tests;
