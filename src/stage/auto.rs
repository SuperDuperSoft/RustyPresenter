//! December 3, 2026: "Automatic", the stage default that follows what is live: songs show Band (chords, sections,
//! next), slide decks and anything with notes show Slides and notes, everything else Classic. Each of the three
//! can be changed in Settings → Stage.
//!
//! Which layout is on stage, first to last:
//! 1. the operator's pick from the top bar's Layout menu, for the live item only (it is let go when another item
//!    goes live, so the stage can never be left in Band during a PowerPoint). It beats the item's own layout because
//!    the operator chose it just now;
//! 2. the live item's own layout (none yet: items don't name a stage layout; kept for when they do);
//! 3. the stage default: a layout, or Automatic, which picks one for the kind of item live;
//! 4. Classic.
//!
//! Ids that name no layout (a deleted one) are skipped. `resolve` is pure; `for_live` reads it from the app.
use super::{presets, strings as s, StageLayout, StageSettings};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The layouts Automatic uses (`StageSettings.auto`).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct AutoLayouts {
    /// A song (lyrics).
    pub songs: Uuid,
    /// A slide deck (PowerPoint, Keynote, PDF, Google Slides, pictures, designed slides), or any item with notes.
    pub decks: Uuid,
    /// Everything else: Bible passages, text, videos, pictures, nothing live.
    pub other: Uuid,
}

impl Default for AutoLayouts {
    fn default() -> Self { AutoLayouts { songs: presets::BAND, decks: presets::SLIDES_NOTES, other: presets::CLASSIC } }
}

/// What kind of thing is live, as Automatic sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveKind {
    Song,
    /// Slides that are pictures or designed slides.
    Deck,
    /// Anything else that has notes for the people on stage.
    Notes,
    /// Everything else, or nothing live.
    Other,
}

/// `kind`: the live item's kind (`LiveItemSummary::kind`), `None` when nothing is live. `has_notes`: a slide of
/// the live item has notes (the item's own notes are on every slide). The whole item is looked at, not only the
/// live slide, so the layout doesn't jump about between slides of one item.
pub fn live_kind(kind: Option<&str>, has_notes: bool) -> LiveKind {
    match kind {
        Some("song") => LiveKind::Song,
        Some("deck" | "design") => LiveKind::Deck,
        Some(_) if has_notes => LiveKind::Notes,
        _ => LiveKind::Other,
    }
}

impl AutoLayouts {
    /// The layout Automatic shows for `kind`.
    pub fn for_kind(&self, kind: LiveKind) -> Uuid {
        match kind { LiveKind::Song => self.songs, LiveKind::Deck | LiveKind::Notes => self.decks, LiveKind::Other => self.other }
    }

    /// The three layouts: songs, slide decks, everything else.
    pub fn all(&self) -> [Uuid; 3] { [self.songs, self.decks, self.other] }

    /// Picks that name `deleted` layouts go back to the usual ones. Returns how many did.
    pub fn clear_deleted(&mut self, deleted: &[Uuid]) -> usize {
        let usual = AutoLayouts::default();
        let mut n = 0;
        for (pick, back) in [(&mut self.songs, usual.songs), (&mut self.decks, usual.decks), (&mut self.other, usual.other)] {
            if deleted.contains(pick) { *pick = back; n += 1 }
        }
        n
    }
}

/// The usual built-in for `kind`, when the church's pick for it was deleted.
fn usual(kind: LiveKind) -> Uuid { AutoLayouts::default().for_kind(kind) }

/// The operator's pick from the top bar, for one item: `item` is the item that was live when it was picked
/// (`None`: nothing was live).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ForNow { pub layout: Uuid, pub item: Option<Uuid> }

impl ForNow {
    /// The pick while `live_item` is live; `None` once another item is.
    pub fn while_live(self, live_item: Option<Uuid>) -> Option<Uuid> { (self.item == live_item).then_some(self.layout) }
}

/// The layout on stage and how it was chosen.
#[derive(Clone, Copy, Debug)]
pub struct Resolved<'a> {
    pub layout: &'a StageLayout,
    /// Automatic chose it.
    pub automatic: bool,
}

impl Resolved<'_> {
    /// Its name for the operator: "Automatic · Band" when Automatic chose it.
    pub fn label(&self) -> String { if self.automatic { s::automatic_shows(&self.layout.name) } else { self.layout.name.clone() } }
}

/// Which layout is on stage (see the module's notes for the order).
pub fn resolve<'a>(church: &'a [StageLayout], settings: &StageSettings, for_now: Option<Uuid>, item_own: Option<Uuid>, kind: LiveKind) -> Resolved<'a> {
    let classic: &'a StageLayout = presets::classic();
    let find = |id: Option<Uuid>| -> Option<&'a StageLayout> { presets::find_layout(church, id?) };
    if let Some(layout) = find(for_now).or_else(|| find(item_own)) { return Resolved { layout, automatic: false } }
    if settings.layout == presets::AUTOMATIC {
        let layout = find(Some(settings.auto.for_kind(kind))).or_else(|| find(Some(usual(kind)))).unwrap_or(classic);
        return Resolved { layout, automatic: true };
    }
    Resolved { layout: find(Some(settings.layout)).unwrap_or(classic), automatic: false }
}

/// What the stage shows for a live view (`for_live`).
#[derive(Clone, Debug)]
pub struct OnStage {
    pub layout: StageLayout,
    /// Its name for the operator ("Automatic · Band").
    pub label: String,
    /// The layout the top bar picked for the live item, when it is the one shown.
    pub picked: Option<Uuid>,
    /// What the stage shows without that pick: "Automatic · Band", or "Usual · Speaker" when the default is a layout.
    pub usual: String,
}

/// The layout on stage for live view `live`, as the stage window and the phone's stage page both draw it.
/// Takes the data lock, then the live lock: call it holding neither.
pub fn for_live(app: &crate::app::App, live: &crate::app::LiveView) -> OnStage {
    let live_item = live.item.as_ref().map(|i| i.item_id);
    let for_now = app.stage_for_now().and_then(|f| f.while_live(live_item));
    let d = app.data();
    let has_notes = {
        let held = app.live();
        held.item.as_ref().filter(|i| Some(i.item_id) == live_item).is_some_and(|i| i.slides.iter().any(|s| !s.notes.trim().is_empty()))
    };
    let kind = live_kind(live.item.as_ref().map(|i| i.kind.as_str()), has_notes);
    let r = resolve(&d.stage_layouts, &d.settings.stage, for_now, None, kind);
    let u = resolve(&d.stage_layouts, &d.settings.stage, None, None, kind);
    let usual = if u.automatic { u.label() } else { s::usual_layout(&u.layout.name) };
    OnStage { picked: for_now.filter(|id| *id == r.layout.id), layout: r.layout.clone(), label: r.label(), usual }
}

#[cfg(test)]
mod tests {
    use super::*;
    use presets::{AUTOMATIC, BAND, CLASSIC, SLIDES_NOTES, SPEAKER, LYRICS_ONLY};

    fn auto() -> StageSettings { StageSettings::default() }
    fn on(settings: &StageSettings, kind: LiveKind) -> Uuid { resolve(&[], settings, None, None, kind).layout.id }

    #[test]
    fn automatic_is_the_new_default_and_no_layout() {
        assert_eq!(auto().layout, AUTOMATIC);
        assert!(presets::find_layout(&[], AUTOMATIC).is_none() && !presets::is_builtin(AUTOMATIC));
        assert_eq!(AUTOMATIC.to_string(), "0005ea6e-00a0-0000-0000-000000000000");
    }

    #[test]
    fn what_is_live_decides_the_kind() {
        assert_eq!(live_kind(Some("song"), true), LiveKind::Song, "a song is a song, notes or not");
        assert_eq!(live_kind(Some("deck"), false), LiveKind::Deck);
        assert_eq!(live_kind(Some("design"), false), LiveKind::Deck);
        assert_eq!(live_kind(Some("scripture"), false), LiveKind::Other);
        assert_eq!(live_kind(Some("scripture"), true), LiveKind::Notes);
        assert_eq!(live_kind(Some("text"), true), LiveKind::Notes);
        assert_eq!(live_kind(Some("video"), false), LiveKind::Other);
        assert_eq!(live_kind(None, false), LiveKind::Other);
    }

    #[test]
    fn automatic_song_band_deck_slides_and_notes_bible_classic() {
        let s = auto();
        assert_eq!(on(&s, LiveKind::Song), BAND);
        assert_eq!(on(&s, LiveKind::Deck), SLIDES_NOTES);
        assert_eq!(on(&s, LiveKind::Notes), SLIDES_NOTES);
        assert_eq!(on(&s, LiveKind::Other), CLASSIC);
        let r = resolve(&[], &s, None, None, LiveKind::Song);
        assert!(r.automatic);
        assert_eq!(r.label(), "Automatic · Band");
    }

    #[test]
    fn a_church_changes_what_automatic_uses() {
        let mut s = auto();
        s.auto = AutoLayouts { songs: LYRICS_ONLY, decks: SPEAKER, other: BAND };
        assert_eq!(on(&s, LiveKind::Song), LYRICS_ONLY);
        assert_eq!(on(&s, LiveKind::Deck), SPEAKER);
        assert_eq!(on(&s, LiveKind::Other), BAND);
        // A deleted pick: the usual one for that kind.
        s.auto.songs = Uuid::from_u128(404);
        assert_eq!(on(&s, LiveKind::Song), BAND);
    }

    #[test]
    fn a_set_default_is_used_for_everything() {
        let s = StageSettings { layout: SPEAKER, ..auto() };
        assert_eq!(on(&s, LiveKind::Song), SPEAKER);
        assert_eq!(on(&s, LiveKind::Deck), SPEAKER);
        let r = resolve(&[], &s, None, None, LiveKind::Deck);
        assert!(!r.automatic);
        assert_eq!(r.label(), "Speaker");
        let gone = StageSettings { layout: Uuid::from_u128(9), ..auto() };
        assert_eq!(on(&gone, LiveKind::Song), CLASSIC);
    }

    #[test]
    fn for_now_beats_the_items_own_which_beats_the_default() {
        let s = auto();
        assert_eq!(resolve(&[], &s, Some(SPEAKER), Some(LYRICS_ONLY), LiveKind::Song).layout.id, SPEAKER);
        assert_eq!(resolve(&[], &s, None, Some(LYRICS_ONLY), LiveKind::Song).layout.id, LYRICS_ONLY);
        assert!(!resolve(&[], &s, Some(SPEAKER), None, LiveKind::Song).automatic);
        // Deleted ones are skipped.
        assert_eq!(resolve(&[], &s, Some(Uuid::from_u128(9)), None, LiveKind::Deck).layout.id, SLIDES_NOTES);
    }

    #[test]
    fn for_now_holds_only_for_its_item() {
        let (a, b) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let pick = ForNow { layout: BAND, item: Some(a) };
        assert_eq!(pick.while_live(Some(a)), Some(BAND));
        assert_eq!(pick.while_live(Some(b)), None);
        assert_eq!(pick.while_live(None), None);
        // Picked while nothing is live (before the service, a pre-service countdown): it shows until something is.
        assert_eq!(ForNow { layout: BAND, item: None }.while_live(None), Some(BAND));
        assert_eq!(ForNow { layout: BAND, item: None }.while_live(Some(a)), None);
        // A PowerPoint goes live after Band was picked for a song: the stage shows its notes again.
        let s = auto();
        assert_eq!(resolve(&[], &s, pick.while_live(Some(b)), None, LiveKind::Deck).layout.id, SLIDES_NOTES);
    }

    #[test]
    fn deleted_picks_go_back_to_the_usual_ones() {
        let ours = Uuid::from_u128(77);
        let mut a = AutoLayouts { songs: ours, decks: ours, other: SPEAKER };
        assert_eq!(a.clear_deleted(&[ours]), 2);
        assert_eq!(a, AutoLayouts { songs: BAND, decks: SLIDES_NOTES, other: SPEAKER });
        assert_eq!(a.clear_deleted(&[ours]), 0);
    }

    #[test]
    fn church_layouts_work_as_automatic_picks() {
        let mut ours = presets::classic().clone();
        (ours.id, ours.name) = (Uuid::from_u128(77), "Worship team".into());
        let church = vec![ours];
        let mut s = auto();
        s.auto.songs = Uuid::from_u128(77);
        let r = resolve(&church, &s, None, None, LiveKind::Song);
        assert_eq!(r.label(), "Automatic · Worship team");
    }

    #[test]
    fn old_band_or_classic_default_moves_to_automatic_once() {
        use crate::model::Settings;
        for old in [BAND, CLASSIC] {
            let mut s: Settings = serde_json::from_str(&format!(r#"{{"stage":{{"layout":"{old}"}}}}"#)).unwrap();
            assert_eq!(s.stage.layout, old, "loads as it was");
            assert!(s.stage.upgrade_to_automatic());
            assert_eq!(s.stage.layout, AUTOMATIC);
            assert_eq!(s.stage.auto, AutoLayouts::default());
            // Picked again after the move: kept.
            s.stage.layout = BAND;
            assert!(!s.stage.upgrade_to_automatic());
            assert_eq!(s.stage.layout, BAND);
            let back: Settings = serde_json::from_value(serde_json::to_value(&s).unwrap()).unwrap();
            assert_eq!(back.stage, s.stage);
        }
    }

    #[test]
    fn a_churchs_own_or_other_default_is_kept() {
        use crate::model::Settings;
        for kept in [Uuid::from_u128(77), SPEAKER] {
            let mut s: Settings = serde_json::from_str(&format!(r#"{{"stage":{{"layout":"{kept}"}}}}"#)).unwrap();
            assert!(s.stage.upgrade_to_automatic(), "the mark is saved");
            assert_eq!(s.stage.layout, kept);
        }
    }

    #[test]
    fn loading_old_data_moves_band_to_automatic_and_saves() {
        let mut d: crate::model::Data = serde_json::from_str(&format!(r#"{{"settings":{{"stage":{{"layout":"{BAND}"}}}}}}"#)).unwrap();
        assert!(d.after_load());
        assert_eq!(d.settings.stage.layout, AUTOMATIC);
        assert!(!d.after_load(), "once");
    }

    #[test]
    fn old_and_new_json_load() {
        use crate::model::Settings;
        let none: Settings = serde_json::from_str(r#"{"lines_per_slide":3}"#).unwrap();
        assert_eq!(none.stage, auto());
        let picks: Settings = serde_json::from_str(&format!(r#"{{"stage":{{"layout":"{AUTOMATIC}","auto":{{"songs":"{LYRICS_ONLY}"}},"automatic_once":true}}}}"#)).unwrap();
        assert_eq!(picks.stage.auto, AutoLayouts { songs: LYRICS_ONLY, ..AutoLayouts::default() });
        assert!(!picks.stage.clone().upgrade_to_automatic());
    }
}
