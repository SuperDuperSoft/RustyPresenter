//! N15: what a slide does when it is taken live (never when it is only previewed or drawn as a thumbnail). Each
//! slide keeps a short list of macro steps, shown as badges on its thumbnail; a "Run macro" step runs that macro's
//! steps in its place. The action palette lists every action there is, as tiles to drag onto a slide.
use crate::automation::Automation;
use crate::automation::macros::{ClearWhich, ItemTarget, Macro, MacroStep};
use crate::automation::preservice::PRE_SERVICE_MACRO_ID;
use crate::lenient::Lenient;
use crate::model::{Data, ServiceItem, Slide};
use crate::sections::{Mapped, map_position, same_on_screen};
use crate::timers::Builtin;
use crate::tr;
use std::collections::BTreeMap;
use uuid::Uuid;

/// A slide can do this many things at the most.
pub const MAX_PER_SLIDE: usize = 8;
/// The palette offers "Go to slide" for this many slides at the most.
const MAX_GO_TO: usize = 20;

/// One item's slide actions, by 0-based slide.
pub type ItemActions = BTreeMap<usize, Vec<Lenient<MacroStep>>>;

pub fn too_many() -> String { tr!("A slide can do up to 8 things.") }
pub fn gone() -> String { tr!("That action was already taken off.") }
pub fn playlists_not_ready() -> String { tr!("Playlists aren't available yet.") }
/// The name a slide's actions run under, in toasts and notices.
pub fn run_name(slide: usize) -> String { tr!("Slide {n}", n = slide + 1) }

/// Slide `slide` of service item `item`'s actions, in order.
pub fn of(a: &Automation, item: Uuid, slide: usize) -> &[Lenient<MacroStep>] {
    a.slide_actions.get(&item).and_then(|m| m.get(&slide)).map_or(&[][..], Vec::as_slice)
}

/// Adds `steps` (one palette tile) to the end of a slide's list.
pub fn add(a: &mut Automation, item: Uuid, slide: usize, steps: Vec<MacroStep>) -> Result<(), String> {
    for s in &steps {
        if let MacroStep::RunMacro { macro_id } = s && !a.macros.iter().any(|m| m.id == *macro_id) { return Err(super::strings::macro_gone()) }
    }
    if of(a, item, slide).len() + steps.len() > MAX_PER_SLIDE { return Err(too_many()) }
    if steps.is_empty() { return Ok(()) }
    a.slide_actions.entry(item).or_default().entry(slide).or_default().extend(steps.into_iter().map(Lenient::Known));
    Ok(())
}

/// Takes action `index` off a slide.
pub fn remove(a: &mut Automation, item: Uuid, slide: usize, index: usize) -> Result<(), String> {
    let m = a.slide_actions.get_mut(&item).ok_or_else(gone)?;
    let list = m.get_mut(&slide).filter(|l| index < l.len()).ok_or_else(gone)?;
    list.remove(index);
    if list.is_empty() { m.remove(&slide); }
    if m.is_empty() { a.slide_actions.remove(&item); }
    Ok(())
}

/// After an edit (`App::edit`): each item's actions follow their slide when the item's slides changed (words,
/// parts, order, a slide added before them), so an action never fires on whatever slide now has its old number.
/// An action whose slide is gone, or whose item is in no service or template any more, is taken off. Items whose
/// slides did not change are left alone, so this never changes what the live slide does.
pub fn follow_edit(before: &Data, after: &mut Data) {
    if after.automation.slide_actions.is_empty() { return }
    let ids: Vec<Uuid> = after.automation.slide_actions.keys().copied().collect();
    // A change of settings (a theme's size, verses a slide) re-splits slides without anyone editing the item: its
    // actions stay on their slide numbers, as before slide actions followed edits.
    let settings_only = before.settings != after.settings;
    for id in ids {
        let Some(item) = find_item(after, id) else {
            after.automation.slide_actions.remove(&id);
            continue;
        };
        // Not in the data before: nothing to follow from.
        let Some(was) = find_item(before, id) else { continue };
        if settings_only && was == item { continue }
        let new = crate::slides::build_item(after, item).2;
        let old = crate::slides::build_item(before, was).2;
        if old == new { continue }
        let Some(m) = after.automation.slide_actions.remove(&id) else { continue };
        let m = follow_slides(&old, &new, m);
        if !m.is_empty() { after.automation.slide_actions.insert(id, m); }
    }
}

/// Item `id` in any service or template (a template's parts keep slide actions too: `planning::carry_automation`).
fn find_item(d: &Data, id: Uuid) -> Option<&ServiceItem> {
    d.services.iter().flat_map(|s| &s.items).chain(d.templates.iter().flat_map(|t| &t.items)).find(|i| i.id == id)
}

/// One item's actions moved from its `old` slides to its `new` ones. Two slides that end up on one keep the first
/// `MAX_PER_SLIDE` steps.
fn follow_slides(old: &[Slide], new: &[Slide], m: ItemActions) -> ItemActions {
    let mut out = ItemActions::new();
    for (k, steps) in m {
        let Some(to) = follow(old, k, new) else { continue };
        let list = out.entry(to).or_default();
        let room = MAX_PER_SLIDE.saturating_sub(list.len());
        list.extend(steps.into_iter().take(room));
    }
    out.retain(|_, l| !l.is_empty());
    out
}

/// Where slide `k` of `old` is in `new`, only when it is really the same slide: a song slide by its part and page
/// (as the live slide follows an edit), else the one slide that looks the same. `None` when it is gone or unsure.
fn follow(old: &[Slide], k: usize, new: &[Slide]) -> Option<usize> {
    let was = old.get(k)?;
    let same_page = |to: usize| match (&was.section, new.get(to).and_then(|s| s.section.as_ref())) {
        (Some(a), Some(b)) => a.label.trim().eq_ignore_ascii_case(b.label.trim()) && a.page == b.page,
        _ => false,
    };
    match map_position(old, k, new) {
        Mapped::Exact(to) => return Some(to),
        // A guess (a page that was cut, a part renamed or taken out): only when it is still that part's page.
        Mapped::Moved(to) if same_page(to) || new.get(to).is_some_and(|s| same_on_screen(was, s)) => return Some(to),
        _ => {}
    }
    // A Bible passage or slide deck with a slide added before it: the one slide that looks the same, if just one.
    let mut same = new.iter().enumerate().filter(|(_, s)| same_on_screen(was, s)).map(|(i, _)| i);
    match (same.next(), same.next()) {
        (Some(i), None) => Some(i),
        // None looks the same, and none was added or taken away: the slide itself was edited (a typo fixed, a box
        // moved in a designed slide). Its actions stay with it.
        (None, _) if was.section.is_none() && old.len() == new.len() && k < new.len() => Some(k),
        _ => None,
    }
}

/// The macro a slide runs: each "Run macro" step becomes that macro's own steps (one level only). With the
/// Pre-service macro in it, it is marked as that one, so the countdown's end works as from its button.
pub fn as_macro(a: &Automation, name: String, steps: &[Lenient<MacroStep>]) -> Macro {
    let mut out = vec![];
    let mut builtin = None;
    for s in steps {
        let inner = match s.known() { Some(MacroStep::RunMacro { macro_id }) => a.macros.iter().find(|m| m.id == *macro_id), _ => None };
        match inner {
            Some(m) => {
                if m.id == PRE_SERVICE_MACRO_ID { builtin = Some(Builtin::PreService) }
                out.extend(m.steps.iter().filter(|s| !matches!(s.known(), Some(MacroStep::RunMacro { .. }))).cloned());
            }
            None => out.push(s.clone()),
        }
    }
    Macro { id: Uuid::nil(), name, steps: out, builtin, ..Macro::default() }
}

/// The audio playlists the palette offers, as (id, name). N13 adds playlists; until then there are none.
pub fn playlists(_data: &Data) -> Vec<(Uuid, String)> { vec![] }

/// The palette's groups, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group { Clear, Play, Timers, Messages, Overlays, Macros, Stage, Themes, Slides }

pub const GROUPS: [Group; 9] =
    [Group::Clear, Group::Play, Group::Timers, Group::Messages, Group::Overlays, Group::Macros, Group::Stage, Group::Themes, Group::Slides];

impl Group {
    pub fn label(self) -> String {
        match self {
            Group::Clear => tr!("Clear"),
            Group::Play => tr!("Play"),
            Group::Timers => tr!("Timers"),
            Group::Messages => tr!("Messages"),
            Group::Overlays => tr!("Overlays"),
            Group::Macros => tr!("Macros"),
            Group::Stage => tr!("Stage screen"),
            Group::Themes => tr!("Themes"),
            Group::Slides => tr!("Slides"),
        }
    }
}

/// One palette tile: what it adds to a slide. `off` says why it can't be used yet (the tile is greyed).
#[derive(Clone, Debug, PartialEq)]
pub struct Tile { pub group: Group, pub label: String, pub steps: Vec<MacroStep>, pub off: Option<String> }

fn tile(group: Group, label: String, steps: Vec<MacroStep>) -> Tile { Tile { group, label, steps, off: None } }

/// Every action a slide can do, by group. `slides` is the selected item's slide count (for "Go to slide").
pub fn palette(data: &Data, slides: usize) -> Vec<Tile> {
    let a = &data.automation;
    let mut t = vec![];
    for (label, step) in [
        (tr!("Clear all"), MacroStep::Clear { which: ClearWhich::All }),
        (tr!("Clear text"), MacroStep::Clear { which: ClearWhich::Slide }),
        (tr!("Clear media & background"), MacroStep::Clear { which: ClearWhich::Media }),
        (tr!("Clear audio"), MacroStep::Clear { which: ClearWhich::Audio }),
        (tr!("Clear overlays"), MacroStep::Clear { which: ClearWhich::Overlays }),
        (tr!("Hide the message"), MacroStep::MessageHide),
        (tr!("Show the logo"), MacroStep::Logo),
    ] {
        t.push(tile(Group::Clear, label, vec![step]));
    }
    if let Some(s) = data.service() {
        for i in &s.items {
            let (title, kind, _) = crate::slides::build_item(data, i);
            if matches!(kind, "video" | "audio" | "image") {
                t.push(tile(Group::Play, tr!("Play “{title}”", title = title), vec![MacroStep::PlayMedia { target: ItemTarget::Titled { title } }]));
            }
        }
    }
    let lists = playlists(data);
    if lists.is_empty() {
        t.push(Tile { group: Group::Play, label: tr!("Play a playlist"), steps: vec![], off: Some(tr!("No playlists yet.")) });
    }
    for (id, name) in lists {
        t.push(tile(Group::Play, tr!("Play playlist “{name}”", name = name), vec![MacroStep::PlayPlaylist { playlist: id }]));
    }
    for d in &a.timers {
        t.push(tile(Group::Timers, tr!("Start “{name}”", name = d.name), vec![MacroStep::TimerRestart { timer: d.id }, MacroStep::TimerShow { timer: d.id }]));
        t.push(tile(Group::Timers, tr!("Stop “{name}”", name = d.name), vec![MacroStep::TimerHide { timer: d.id }, MacroStep::TimerReset { timer: d.id }]));
    }
    for m in &a.messages {
        let fields = crate::automation::messages::parse(&m.text).fields;
        let mut x = tile(Group::Messages, tr!("Show “{name}”", name = m.name), vec![MacroStep::MessageShow { template: m.id, values: BTreeMap::new() }]);
        if !fields.is_empty() { x.off = Some(tr!("This message has blanks to fill in. Put it in a macro instead.")) }
        t.push(x);
    }
    for o in &data.overlays {
        t.push(tile(Group::Overlays, tr!("“{name}” on", name = o.name), vec![MacroStep::Overlay { id: o.id, on: true }]));
        t.push(tile(Group::Overlays, tr!("“{name}” off", name = o.name), vec![MacroStep::Overlay { id: o.id, on: false }]));
    }
    for m in &a.macros {
        t.push(tile(Group::Macros, tr!("Run “{name}”", name = m.name), vec![MacroStep::RunMacro { macro_id: m.id }]));
    }
    for l in crate::stage::presets::builtins().iter().chain(&data.stage_layouts) {
        t.push(tile(Group::Stage, tr!("Stage: {name}", name = l.name), vec![MacroStep::StageLayout { layout: l.id }]));
    }
    t.push(tile(Group::Stage, tr!("Let the stage layout follow the slides"), vec![MacroStep::StageLayoutAuto]));
    t.push(tile(Group::Stage, tr!("Hide the stage message"), vec![MacroStep::StageMessageHide]));
    // 1.3b: the livestream's scene, in the Stage group (both are what other screens show).
    // The church's own scenes after the built-in ones, kept by their id.
    let own = &data.settings.record.own_scenes;
    for s in crate::stream::own_scenes::all(own) {
        t.push(tile(Group::Stage, tr!("Livestream: {name}", name = crate::stream::own_scenes::name(s, own)), vec![MacroStep::StreamScene { scene: Some(s) }]));
    }
    t.push(tile(Group::Stage, tr!("Livestream: automatic"), vec![MacroStep::StreamScene { scene: None }]));
    t.push(tile(Group::Stage, tr!("Start a clip of the recording"), vec![MacroStep::Clip { start: true }]));
    t.push(tile(Group::Stage, tr!("End the clip"), vec![MacroStep::Clip { start: false }]));
    // PTZ cameras with a control address: each saved position.
    for (camera, position) in crate::stream::ptz::moves(&data.settings.record) {
        t.push(tile(Group::Stage, crate::stream::ptz::label(camera, position), vec![MacroStep::CameraPosition { camera, position }]));
    }
    for r in data.catalog().rows() {
        t.push(tile(Group::Themes, tr!("Theme: {name}", name = r.name), vec![MacroStep::UseTheme { theme: r.id }]));
    }
    t.push(Tile { group: Group::Themes, label: tr!("Change what a screen shows"), steps: vec![], off: Some(super::strings::screen_views_not_yet()) });
    for n in 0..slides.clamp(1, MAX_GO_TO) {
        t.push(tile(Group::Slides, tr!("Go to slide {n}", n = n + 1), vec![MacroStep::GoToSlide { slide: n }]));
    }
    for (label, step) in [
        (tr!("Next slide"), MacroStep::Next),
        (tr!("Pause automatic slides"), MacroStep::AutoAdvance { on: false }),
        (tr!("Resume automatic slides"), MacroStep::AutoAdvance { on: true }),
    ] {
        t.push(tile(Group::Slides, label, vec![step]));
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timers::SERMON_ID;

    const ITEM: Uuid = Uuid::from_u128(0x1);

    fn steps(n: usize) -> Vec<Lenient<MacroStep>> { vec![Lenient::Known(MacroStep::Logo); n] }

    #[test]
    fn actions_follow_their_song_part_when_the_order_changes() {
        use crate::sections::refs::kit;
        let lyrics = "Verse 1\na\nChorus\nx\nVerse 2\nc";
        let old = kit::song(lyrics, &["Verse 1", "Chorus", "Verse 2"], 1);
        let new = kit::song(lyrics, &["Chorus", "Verse 1", "Chorus", "Verse 2"], 1);
        let m = ItemActions::from([(1, steps(1)), (2, steps(2))]);
        let got = follow_slides(&old, &new, m);
        assert_eq!(got.keys().copied().collect::<Vec<_>>(), [2, 3], "the chorus and Verse 2 moved one on");
        assert_eq!(got[&3].len(), 2);
        // Verse 2 taken out: its actions go, not onto another slide.
        let cut = kit::song("Verse 1\na\nChorus\nx", &[], 1);
        let got = follow_slides(&old, &cut, ItemActions::from([(2, steps(1)), (0, steps(1))]));
        assert_eq!(got.keys().copied().collect::<Vec<_>>(), [0]);
    }

    #[test]
    fn plain_slides_follow_the_slide_that_looks_the_same() {
        use crate::sections::refs::kit;
        let old = kit::plain(&["a", "b", "c"]);
        let got = follow_slides(&old, &kit::plain(&["new", "a", "b", "c"]), ItemActions::from([(2, steps(1))]));
        assert_eq!(got.keys().copied().collect::<Vec<_>>(), [3], "a slide added before it");
        let got = follow_slides(&old, &kit::plain(&["a", "b"]), ItemActions::from([(2, steps(1))]));
        assert!(got.is_empty(), "its slide is gone, so it never fires on another one");
        let got = follow_slides(&old, &kit::plain(&["c", "c", "a"]), ItemActions::from([(2, steps(1))]));
        assert!(got.is_empty(), "two slides look the same: unsure, so taken off");
        let got = follow_slides(&old, &kit::plain(&["a", "b", "c, fixed"]), ItemActions::from([(2, steps(1))]));
        assert_eq!(got.keys().copied().collect::<Vec<_>>(), [2], "the slide itself edited: its action stays");
    }

    #[test]
    fn an_edit_moves_actions_and_drops_those_of_items_taken_out() {
        let item = |body: &str| -> crate::model::ServiceItem {
            serde_json::from_value(serde_json::json!({ "id": ITEM, "kind": "text", "title": "W", "body": body })).unwrap()
        };
        let other = Uuid::from_u128(0x2);
        let mut before = Data::default();
        let mut service = crate::model::Service::new("S");
        service.items.push(item("a\n\nb\n\nc"));
        // New data starts with an empty service of its own: this one is the only one.
        before.services.clear();
        before.services.push(service);
        // A template's part keeps its slide actions (Copy from template carries them over).
        let kept = Uuid::from_u128(0x3);
        let mut part = item("t");
        part.id = kept;
        before.templates.push(crate::model::ServiceTemplate { id: Uuid::from_u128(0x4), name: "T".into(), day: None, items: vec![part] });
        add(&mut before.automation, ITEM, 2, vec![MacroStep::Logo]).unwrap();
        add(&mut before.automation, other, 0, vec![MacroStep::Logo]).unwrap();
        add(&mut before.automation, kept, 0, vec![MacroStep::Logo]).unwrap();
        let mut after = before.clone();
        after.services[0].items[0] = item("new\n\na\n\nb\n\nc");
        follow_edit(&before, &mut after);
        assert!(of(&after.automation, ITEM, 2).is_empty(), "not on the slide that now has its number");
        assert_eq!(of(&after.automation, ITEM, 3).len(), 1, "on the slide it was put on");
        assert!(!after.automation.slide_actions.contains_key(&other), "an item in no service keeps none");
        assert_eq!(of(&after.automation, kept, 0).len(), 1, "a template's part keeps its own");
        // Nothing changed: nothing moves.
        let same = after.clone();
        follow_edit(&same, &mut after);
        assert_eq!(after.automation.slide_actions, same.automation.slide_actions);
    }

    #[test]
    fn add_and_remove_keep_the_map_tidy() {
        let mut a = Automation::seeded();
        add(&mut a, ITEM, 2, vec![MacroStep::Logo, MacroStep::Next]).unwrap();
        add(&mut a, ITEM, 2, vec![MacroStep::MessageHide]).unwrap();
        assert_eq!(of(&a, ITEM, 2).len(), 3);
        assert!(of(&a, ITEM, 0).is_empty());
        remove(&mut a, ITEM, 2, 1).unwrap();
        assert_eq!(of(&a, ITEM, 2), [Lenient::Known(MacroStep::Logo), Lenient::Known(MacroStep::MessageHide)]);
        assert_eq!(remove(&mut a, ITEM, 2, 5), Err(gone()));
        remove(&mut a, ITEM, 2, 0).unwrap();
        remove(&mut a, ITEM, 2, 0).unwrap();
        assert!(a.slide_actions.is_empty(), "an empty slide and item go");
    }

    #[test]
    fn a_slide_holds_eight_at_most_and_only_real_macros() {
        let mut a = Automation::seeded();
        add(&mut a, ITEM, 0, vec![MacroStep::Logo; 7]).unwrap();
        assert_eq!(add(&mut a, ITEM, 0, vec![MacroStep::Logo; 2]), Err(too_many()));
        assert_eq!(of(&a, ITEM, 0).len(), 7, "nothing of a refused tile is added");
        let e = add(&mut a, ITEM, 1, vec![MacroStep::RunMacro { macro_id: Uuid::from_u128(9) }]);
        assert_eq!(e, Err(super::super::strings::macro_gone()));
    }

    #[test]
    fn run_macro_steps_become_the_macros_steps() {
        let mut a = Automation::seeded();
        crate::automation::apply_preservice(&mut a, Default::default());
        let walk = Macro { id: Uuid::from_u128(0xa), name: "Walk".into(), steps: vec![Lenient::Known(MacroStep::Logo)], ..Macro::default() };
        a.macros.push(walk);
        let steps = [MacroStep::Next, MacroStep::RunMacro { macro_id: Uuid::from_u128(0xa) }, MacroStep::RunMacro { macro_id: Uuid::from_u128(0xdead) }]
            .map(Lenient::Known);
        let m = as_macro(&a, "Slide 1".into(), &steps);
        assert_eq!(m.steps, [MacroStep::Next, MacroStep::Logo, MacroStep::RunMacro { macro_id: Uuid::from_u128(0xdead) }].map(Lenient::Known));
        assert_eq!(m.builtin, None);
        let m = as_macro(&a, "Slide 1".into(), &[Lenient::Known(MacroStep::RunMacro { macro_id: PRE_SERVICE_MACRO_ID })]);
        assert_eq!(m.builtin, Some(Builtin::PreService));
        assert!(m.steps.contains(&Lenient::Known(MacroStep::TimerShow { timer: crate::timers::PRE_SERVICE_TIMER_ID })));
    }

    #[test]
    fn palette_has_every_kind_of_action() {
        let mut d = Data::default();
        crate::automation::apply_preservice(&mut d.automation, Default::default());
        let tiles = palette(&d, 3);
        for g in GROUPS.iter().filter(|g| **g != Group::Overlays) {
            assert!(tiles.iter().any(|t| t.group == *g), "{g:?} has tiles");
        }
        let start = tiles.iter().find(|t| t.label == "Start “Sermon”").unwrap();
        assert_eq!(start.steps, [MacroStep::TimerRestart { timer: SERMON_ID }, MacroStep::TimerShow { timer: SERMON_ID }]);
        assert!(tiles.iter().any(|t| t.label == "Run “Start countdown”"));
        assert!(tiles.iter().any(|t| t.label == "Stage: Classic"), "{:?}", tiles.iter().filter(|t| t.group == Group::Stage).map(|t| &t.label).collect::<Vec<_>>());
        assert!(tiles.iter().any(|t| t.label == "Theme: Standard"));
        let playlist = tiles.iter().find(|t| t.label == "Play a playlist").unwrap();
        assert!(playlist.off.is_some() && playlist.steps.is_empty(), "a stub until N13");
        assert!(tiles.iter().any(|t| t.steps == [MacroStep::StageLayoutAuto]));
        let go: Vec<_> = tiles.iter().filter(|t| matches!(t.steps[..], [MacroStep::GoToSlide { .. }])).map(|t| t.label.as_str()).collect();
        assert_eq!(go, ["Go to slide 1", "Go to slide 2", "Go to slide 3"], "one for each slide of the item");
        assert_eq!(palette(&d, 0).iter().filter(|t| t.label.starts_with("Go to slide")).count(), 1);
        let look = tiles.iter().find(|t| t.label == "Change what a screen shows").unwrap();
        assert!(look.off.is_some(), "a stub until screen views");
        let nursery = tiles.iter().find(|t| t.label == "Show “Nursery”").unwrap();
        assert!(nursery.off.is_some(), "a message with blanks needs a macro");
    }

    #[test]
    fn a_camera_that_can_be_moved_has_its_positions_as_actions() {
        let mut d = Data::default();
        assert!(!palette(&d, 1).iter().any(|t| matches!(t.steps[..], [MacroStep::CameraPosition { .. }])), "no camera control: none");
        d.settings.record.camera = "Cam A".into();
        d.settings.record.camera_control = "192.168.1.60".into();
        let moves: Vec<(String, Vec<MacroStep>)> = palette(&d, 1).into_iter().filter(|t| matches!(t.steps[..], [MacroStep::CameraPosition { .. }]))
            .map(|t| (t.label, t.steps)).collect();
        assert_eq!(moves.len(), usize::from(crate::stream::ptz::POSITIONS));
        assert_eq!(moves[2], ("Camera 1: position 3".to_string(), vec![MacroStep::CameraPosition { camera: 1, position: 3 }]));
    }

    #[test]
    fn new_steps_round_trip() {
        for s in [MacroStep::PlayMedia { target: ItemTarget::Titled { title: "Walk-in".into() } }, MacroStep::PlayPlaylist { playlist: ITEM },
            MacroStep::UseTheme { theme: ITEM }, MacroStep::GoToSlide { slide: 3 }, MacroStep::RunMacro { macro_id: ITEM }] {
            let json = serde_json::to_string(&s).unwrap();
            assert_eq!(serde_json::from_str::<MacroStep>(&json).unwrap(), s, "{json}");
        }
    }
}
