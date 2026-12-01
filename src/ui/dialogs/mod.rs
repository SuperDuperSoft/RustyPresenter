//! The operator's dialogs (`operator.js:353-1000`) as overlays inside the operator window (`ui/dialogs/`): Slint
//! 1.18 has no modal or owner-window API (native spec §6). One dialog at a time, swapped in place like the web's
//! single `<dialog>`; confirm and prompt questions (`ask`) stack above it, or above the bare window.
pub mod about;
pub mod add;
pub mod add_media;
pub mod add_youtube;
pub mod ask;
pub mod automation;
pub mod background;
pub mod design_editor;
pub mod find_verse;
pub mod item_edit;
pub mod music;
pub mod network;
pub mod overlays;
pub mod phone;
pub mod print;
pub mod quick_search;
pub mod screens;
pub mod services;
pub mod settings;
pub mod slide_breaks;
pub mod settings_audio;
pub mod settings_bible;
pub mod settings_follow;
pub mod settings_model;
pub mod settings_graphics;
pub mod settings_keys;
pub mod settings_language;
pub mod settings_look;
pub mod settings_media;
pub mod settings_record;
pub mod settings_sound;
pub mod settings_phone;
pub mod settings_sections;
pub mod settings_themes;
pub mod settings_find;
pub mod settings_window;
pub mod show_message;
pub mod song_editor;
pub mod songselect;
pub mod songs_folder;
pub mod stage_layouts;
pub mod stream_more;
pub mod stream_scenes;
pub mod go_live_helper;
pub mod getting_started;
pub mod settings_stream_extras;
pub mod translation_editor;
pub mod update;
pub mod usage;
#[path = "../../strings/dialogs.rs"]
pub mod strings;
#[path = "../../strings/add.rs"]
pub mod add_strings;

use crate::ui::operator::{view, window::Operator};
use std::rc::{Rc, Weak};
use uuid::Uuid;

pub use ask::{choose, choose3, confirm, prompt};

/// The tiles of Add to service (`operator.js:385-388`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AddTab { #[default] Song, Scripture, Media, Deck, Text }

/// The pages of Settings (November 17, 2026 reorganisation), in the sidebar's order: `settings::tab_index` is a
/// page's place, which `ui/dialogs/settings.slint` switches on. Each is in one category (`settings_find::category`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Hash)]
pub enum SettingsTab {
    // General
    Language,
    /// Screens and graphics.
    Video,
    // Look
    #[default]
    Look,
    Themes,
    // Songs
    Songs,
    Sections,
    SongSelect,
    /// Songs → Songs folder (`songs_folder`).
    SongsFolder,
    // Bible
    Bible,
    BibleOnline,
    // Video and media: pictures and videos.
    Media,
    // Sound in the room.
    Sound,
    // Stage screen.
    Stage,
    // Remote and network
    Remote,
    PhoneStage,
    PhoneCamMic,
    OtherGear,
    // Keys: keyboard shortcuts, clear groups.
    Help,
    ClearGroups,
    // Auto-follow
    AutoFollow,
    FollowModel,
    FollowPractice,
    FollowReview,
    // Livestream
    StreamWhere,
    StreamPicture,
    StreamCameras,
    StreamSound,
    StreamScenes,
    Recording,
    StreamCaptions,
    StreamNdi,
    StreamSetups,
    // Backups
    Backups,
    // Help and about
    About,
}

impl SettingsTab {
    /// Every page, in the sidebar's order.
    pub const ALL: [SettingsTab; 34] = [
        SettingsTab::Language, SettingsTab::Video, SettingsTab::Look, SettingsTab::Themes, SettingsTab::Songs, SettingsTab::Sections,
        SettingsTab::SongSelect, SettingsTab::SongsFolder, SettingsTab::Bible, SettingsTab::BibleOnline, SettingsTab::Media, SettingsTab::Sound, SettingsTab::Stage,
        SettingsTab::Remote, SettingsTab::PhoneStage, SettingsTab::PhoneCamMic, SettingsTab::OtherGear, SettingsTab::Help,
        SettingsTab::ClearGroups, SettingsTab::AutoFollow, SettingsTab::FollowModel, SettingsTab::FollowPractice, SettingsTab::FollowReview,
        SettingsTab::StreamWhere, SettingsTab::StreamPicture, SettingsTab::StreamCameras, SettingsTab::StreamSound, SettingsTab::StreamScenes,
        SettingsTab::Recording, SettingsTab::StreamCaptions, SettingsTab::StreamNdi, SettingsTab::StreamSetups, SettingsTab::Backups,
        SettingsTab::About,
    ];

    /// The page at `i` in the sidebar's order.
    pub fn at(i: usize) -> Option<SettingsTab> { Self::ALL.get(i).copied() }

    /// Its name as saved for "remember the last page" (stable across new pages).
    pub fn key(self) -> String { format!("{self:?}") }

    pub fn from_key(k: &str) -> Option<SettingsTab> { Self::ALL.into_iter().find(|t| t.key() == k) }
}

/// The dialogs of the web operator; one at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogKind {
    Add(AddTab),
    /// `None` is a new song; `add_after` adds it to the service once saved (`openSongEditor`, `operator.js:656`).
    SongEditor { song_id: Option<Uuid>, add_after: bool },
    ItemEdit(Uuid),
    Services,
    /// Print or save one service (FEAT-6b).
    Print(Uuid),
    Screens,
    Phone,
    /// The song use report (FEAT-7 §3.3).
    Usage,
    /// The stage layout editor (FEAT-3 §3.6).
    StageLayouts,
    /// The saved overlays and the overlay editor (FEAT-1 §3.6).
    Overlays,
    /// Timers, messages, macros and the pre-service countdown (FEAT-2).
    Automation,
    /// Show a message on the audience screen (FEAT-2 §3.3).
    ShowMessage,
    /// Find a verse by its words (FEAT-5 §3.1).
    FindVerse,
    /// Where a passage's slides break (FEAT-5 §3.3).
    SlideBreaks(Uuid),
    /// N14: Ctrl+F finds a song, file, slide set or service.
    QuickSearch,
    /// The app's words in a language, edited in the app (Settings → Translations…).
    Translations,
    /// N13: the walk-in music's songs, shuffle and volume.
    Music,
    /// N26: the slide editor on a designed item (`None`: new slides).
    Design(Option<Uuid>),
    /// Settings → Livestream → Scenes → Your scenes… (the church's own livestream scenes).
    StreamScenes,
    /// Go Live with nowhere to stream to: the first-time helper's steps.
    GoLiveHelper,
    /// Songs from SongSelect: the songs the church downloads in its own browser come in (`songselect`).
    SongSelect,
    /// Getting started: the few first steps, shown once on a new install and from Help.
    GettingStarted,
}

impl DialogKind {
    /// The three dialogs that set the web `dialogRefresh` (`operator.js:388, 827, 859`). The others are never
    /// redrawn by an update, so a phone or a conversion never wipes what the user typed.
    pub fn refreshes(&self) -> bool { matches!(self, DialogKind::Add(_) | DialogKind::Screens | DialogKind::Phone) }

    /// `dialog(…, { wide: true })`: the song editor and Settings.
    pub fn wide(&self) -> bool { matches!(self, DialogKind::SongEditor { .. } | DialogKind::Usage | DialogKind::StageLayouts | DialogKind::Overlays | DialogKind::Automation | DialogKind::FindVerse | DialogKind::SlideBreaks(_) | DialogKind::Translations | DialogKind::Design(_) | DialogKind::StreamScenes) }

    /// A fixed height whatever is in it: the wide ones and Add, which switch tabs or views (switching must never
    /// resize or move the dialog).
    pub fn tall(&self) -> bool { self.wide() || matches!(self, DialogKind::Add(_) | DialogKind::Screens) }

    /// The name the window's dialog layer switches its content on.
    pub fn id(&self) -> &'static str {
        match self {
            DialogKind::Add(_) => "add",
            DialogKind::SongEditor { .. } => "song-editor",
            DialogKind::ItemEdit(_) => "item-edit",
            DialogKind::Services => "services",
            DialogKind::Print(_) => "print",
            DialogKind::Screens => "screens",
            DialogKind::Phone => "phone",
            DialogKind::Usage => "usage",
            DialogKind::StageLayouts => "stage-layouts",
            DialogKind::Overlays => "overlays",
            DialogKind::Automation => "automation",
            DialogKind::ShowMessage => "show-message",
            DialogKind::FindVerse => "find-verse",
            DialogKind::SlideBreaks(_) => "slide-breaks",
            DialogKind::QuickSearch => "quick-search",
            DialogKind::Translations => "translations",
            DialogKind::Music => "music",
            DialogKind::Design(_) => "design",
            DialogKind::StreamScenes => "stream-scenes",
            DialogKind::GoLiveHelper => "go-live-helper",
            DialogKind::SongSelect => "songselect",
            DialogKind::GettingStarted => "getting-started",
        }
    }
}

/// What the open dialog asked to run later, and the questions waiting to be answered (the top one is shown).
#[derive(Default)]
pub struct DialogHooks {
    pub(crate) on_close: Option<Box<dyn FnOnce(&Rc<Operator>)>>,
    pub(crate) refresh: Option<Rc<dyn Fn(&Rc<Operator>)>>,
    /// Asked instead of closing when the person closes the dialog (Esc or X): an editor asks "discard?" first.
    pub(crate) close_request: Option<Rc<dyn Fn(&Rc<Operator>)>>,
    pub(crate) asks: Vec<ask::Ask>,
    /// Run once on the first full read started after they were asked for, whatever the dialog (`on_next_read`):
    /// the newest read number when each was asked for, and what to run.
    pub(crate) next_read: Vec<(u64, Box<dyn FnOnce(&Rc<Operator>)>)>,
}

impl Operator {
    /// The open dialog, if any.
    pub fn dialog(&self) -> Option<DialogKind> { self.state.borrow().dialog }

    /// Shows `kind`, replacing the open dialog in place (the web reuses one `<dialog>`; the replaced one's
    /// close hook does not run, as `d.onclose` is simply replaced there). The caller then sets its hooks.
    pub fn open_dialog(&self, kind: DialogKind) {
        let title = self.dialog_title(kind);
        let old = {
            let mut st = self.state.borrow_mut();
            st.dialog = Some(kind);
            st.fill = None;
            (st.dialogs.on_close.take(), st.dialogs.refresh.take(), std::mem::take(&mut st.dialogs.next_read), st.dialogs.close_request.take())
        };
        drop(old);
        self.ui.set_dialog_title(title.into());
        self.ui.set_dialog_wide(kind.wide());
        self.ui.set_dialog_tall(kind.tall());
        self.ui.set_dialog_kind(kind.id().into());
        self.ui.set_dialog_open(true);
        // A dialog already up keeps its shell, so its key scope is told to take the keyboard again; a new shell
        // takes it as it is made.
        if self.state.borrow().asks == 0 { self.ui.invoke_focus_dialog(); }
    }

    /// Closes the dialog (X, Esc or a finished action), runs its close hook and gives the keyboard back.
    pub fn close_dialog(&self) {
        let (was, on_close, refresh) = {
            let mut st = self.state.borrow_mut();
            st.fill = None;
            (st.dialog.take(), st.dialogs.on_close.take(), (st.dialogs.refresh.take(), std::mem::take(&mut st.dialogs.next_read), st.dialogs.close_request.take()))
        };
        drop(refresh);
        if was.is_none() { return }
        self.ui.set_dialog_open(false);
        self.ui.set_dialog_kind("".into());
        if self.state.borrow().asks == 0 { self.ui.invoke_focus_keys(); }
        if let (Some(hook), Some(op)) = (on_close, self.me.upgrade()) { hook(&op) }
    }

    /// Runs `hook` when the open dialog closes (the web `onClose`; Phone stops pairing).
    pub fn on_dialog_close(&self, hook: impl FnOnce(&Rc<Operator>) + 'static) {
        let mut st = self.state.borrow_mut();
        if st.dialog.is_some() { st.dialogs.on_close = Some(Box::new(hook)); }
    }

    /// Runs `ask` instead of closing when the person closes the open dialog with Esc or X (an editor with unsaved
    /// changes asks first, then calls `close_dialog` itself). `close_dialog` from code still closes at once.
    pub fn on_dialog_close_request(&self, ask: impl Fn(&Rc<Operator>) + 'static) {
        let mut st = self.state.borrow_mut();
        if st.dialog.is_some() { st.dialogs.close_request = Some(Rc::new(ask)); }
    }

    /// Esc or X on the dialog: its close request when it set one, else it closes.
    pub(crate) fn request_dialog_close(self: &Rc<Self>) {
        // Taken out of the borrow first: the request asks a question and may close the dialog, which borrow again.
        let ask = self.state.borrow().dialogs.close_request.clone();
        match ask {
            Some(ask) => ask(self),
            None => self.close_dialog(),
        }
    }

    /// Redraws the open dialog after each `Data` or conversion update (the web `dialogRefresh`). Only Add, Screens
    /// and Phone are ever redrawn (`DialogKind::refreshes`).
    pub fn on_dialog_refresh(&self, redraw: impl Fn(&Rc<Operator>) + 'static) {
        let mut st = self.state.borrow_mut();
        if st.dialog.is_some() { st.dialogs.refresh = Some(Rc::new(redraw)); }
    }

    /// Runs `then` once, on the first full read that starts after this call, while this dialog stays open: the
    /// web's `await refresh(); redraw()` after an action, for any dialog (Settings is never redrawn by
    /// `on_dialog_refresh`). Asks the follower for that read, so it comes even when the core's own update was applied
    /// first. A snapshot from an older read (a conversion's progress patch, the Screens dialog's late redraw) never
    /// runs it: that would draw the state from before the action.
    pub fn on_next_read(&self, then: impl FnOnce(&Rc<Operator>) + 'static) {
        {
            let mut st = self.state.borrow_mut();
            if st.dialog.is_none() && !settings::is_open(self) { return }
            st.dialogs.next_read.push((view::read_number(), Box::new(then)));
        }
        self.request_refresh();
    }

    /// Called by `apply_snapshot` when the core's data changed, and to redraw the open dialog from the newest
    /// snapshot. Runs the `on_next_read` callbacks that this snapshot's read is new enough for.
    pub fn dialog_refresh(&self) {
        let (next, redraw) = {
            let mut st = self.state.borrow_mut();
            let redraw = st.dialog.filter(DialogKind::refreshes).and_then(|_| st.dialogs.refresh.clone());
            let read = st.snap.as_ref().map_or(0, |s| s.read);
            let (due, wait) = std::mem::take(&mut st.dialogs.next_read).into_iter().partition(|(after, _)| read > *after);
            st.dialogs.next_read = wait;
            (due.into_iter().map(|(_, then)| then).collect::<Vec<Box<dyn FnOnce(&Rc<Operator>)>>>(), redraw)
        };
        let Some(op) = self.me.upgrade() else { return };
        for then in next { then(&op) }
        if let Some(redraw) = redraw { redraw(&op) }
    }

    fn dialog_title(&self, kind: DialogKind) -> String {
        match kind {
            DialogKind::Add(_) => strings::add().into(),
            DialogKind::SongEditor { song_id: None, .. } => strings::new_song().into(),
            DialogKind::SongEditor { .. } => strings::edit_song().into(),
            // `dialog(it.title, …)` (`operator.js:796`).
            DialogKind::ItemEdit(id) => self.state.borrow().snap.as_ref()
                .and_then(|s| s.items.iter().find(|i| i.id == id).map(|i| i.title.clone()))
                .unwrap_or_default(),
            DialogKind::Services => strings::services().into(),
            DialogKind::Print(_) => print::title().into(),
            DialogKind::Screens => strings::screens().into(),
            DialogKind::Phone => strings::phone().into(),
            DialogKind::Usage => crate::usage::strings::title().into(),
            DialogKind::StageLayouts => crate::stage::strings::editor_title().into(),
            DialogKind::Overlays => crate::theme::strings::overlays_title(),
            DialogKind::Automation => crate::tr!("Automation"),
            DialogKind::ShowMessage => crate::tr!("Show message"),
            DialogKind::FindVerse => crate::scripture::strings::find_a_verse(),
            DialogKind::SlideBreaks(_) => crate::scripture::strings::slide_breaks(),
            DialogKind::QuickSearch => quick_search::title(),
            DialogKind::Translations => translation_editor::title(),
            DialogKind::Music => crate::tr!("Walk-in music"),
            DialogKind::Design(_) => crate::design::strings::editor_title(),
            DialogKind::StreamScenes => stream_scenes::title(),
            DialogKind::GoLiveHelper => go_live_helper::title(),
            DialogKind::SongSelect => songselect::title(),
            DialogKind::GettingStarted => getting_started::title(),
        }
    }
}

/// Connects the dialog layer's callbacks. They hold a `Weak`, so the window does not keep itself alive.
pub(crate) fn wire(op: &Rc<Operator>) {
    let me: Weak<Operator> = Rc::downgrade(op);
    op.ui.on_dialog_close(move || if let Some(op) = me.upgrade() { op.request_dialog_close() });
    let me: Weak<Operator> = Rc::downgrade(op);
    op.ui.on_ask_answer(move |ok, text| if let Some(op) = me.upgrade() { ask::answer(&op, ok, text.into()) });
    let me = Rc::downgrade(op);
    op.ui.on_ask_other(move || if let Some(op) = me.upgrade() { ask::answer_other(&op) });
    let me = Rc::downgrade(op);
    op.ui.on_ask_third(move || if let Some(op) = me.upgrade() { ask::answer_third(&op) });
    add::wire_add_button(op);
    services::wire(op);
    print::wire(op);
    screens::wire(op);
    phone::wire(op);
    settings::wire(op);
    usage::wire(op);
    stage_layouts::wire(op);
    go_live_helper::wire(op);
    getting_started::wire(op);
    settings_stream_extras::wire(op);
}

#[cfg(test)]
#[path = "fit_small_tests.rs"]
mod fit_small_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        app::{App, LiveUpdate, test_app},
        live::Command,
        model::{ItemKind, ServiceItem},
        ui::{operator::{view::OperatorSnapshot, window::testing::{find, open, refresh}}},
    };
    use slint::{SharedString, platform::{Key, PointerEventButton, WindowEvent}};
    use std::{cell::{Cell, RefCell}, sync::Arc};

    #[test]
    fn dialog_refresh_only_for_add_screens_phone() {
        let refreshing: Vec<DialogKind> = [
            DialogKind::Add(AddTab::Media), DialogKind::SongEditor { song_id: None, add_after: false }, DialogKind::ItemEdit(Uuid::nil()),
            DialogKind::Services, DialogKind::Screens, DialogKind::Phone, DialogKind::Usage,
        ].into_iter().filter(DialogKind::refreshes).collect();
        assert_eq!(refreshing, [DialogKind::Add(AddTab::Media), DialogKind::Screens, DialogKind::Phone]);

        // In the window: a new read redraws Add, never Settings; a job's progress patch redraws nothing.
        let app = test_app();
        let op = opened(&app);
        let count = |kind: DialogKind| {
            op.open_dialog(kind);
            let n = Rc::new(Cell::new(0));
            let seen = n.clone();
            op.on_dialog_refresh(move |_| seen.set(seen.get() + 1));
            refresh(&op);
            let snap = op.state.borrow().snap.clone().unwrap();
            op.apply_snapshot(Arc::new(OperatorSnapshot::clone(&snap)));
            n.get()
        };
        assert_eq!(count(DialogKind::Add(AddTab::Song)), 1, "the read, not the patch that shares its data");
        assert_eq!(count(DialogKind::Screens), 1);
        assert_eq!(count(DialogKind::Phone), 1);
        assert_eq!(count(DialogKind::Usage), 0);
        assert_eq!(count(DialogKind::SongEditor { song_id: None, add_after: true }), 0);
        assert_eq!(count(DialogKind::Services), 0);
    }

    #[test]
    fn next_read_waits_for_a_read_started_after_it() {
        let app = test_app();
        let op = opened(&app);
        op.open_dialog(DialogKind::Usage);
        let ran = Rc::new(Cell::new(0));
        let r = ran.clone();
        // As `on_next_read` registers it, minus the read it asks for (the follower's read comes later in the app).
        op.state.borrow_mut().dialogs.next_read.push((view::read_number(), Box::new(move |_| r.set(r.get() + 1))));
        // A conversion's progress patch: an older read with new `data`.
        let mut patched = OperatorSnapshot::clone(&op.state.borrow().snap.clone().unwrap());
        Arc::make_mut(&mut patched.data).songs.clear();
        op.apply_snapshot(Arc::new(patched));
        assert_eq!(ran.get(), 0, "a patch of an older read is not the read it waits for");
        op.dialog_refresh(); // the Screens dialog's late redraw
        assert_eq!(ran.get(), 0);
        refresh(&op);
        assert_eq!(ran.get(), 1, "the next full read runs it");
        refresh(&op);
        assert_eq!(ran.get(), 1, "once");
    }

    fn add_text(app: &App, title: &str, body: &str) -> Uuid {
        let item = ServiceItem { id: Uuid::new_v4(), kind: ItemKind::Text { title: title.into(), body: body.into(), layout: Default::default() }, background: None, notes: String::new(), theme: None };
        app.data().services[0].items.push(item.clone());
        item.id
    }

    fn opened(app: &Arc<App>) -> Rc<Operator> {
        let op = open(app);
        op.window().set_size(slint::LogicalSize::new(1520.0, 900.0));
        slint::platform::update_timers_and_animations();
        refresh(&op);
        live(&op);
        op
    }

    fn live(op: &Operator) { op.apply_live(LiveUpdate::new(op.app().live_view())); }

    fn show(op: &Operator, item_id: Uuid, slide: usize) {
        op.ops().cmd(Command::Show { item_id, slide }, None, |o| assert!(o.ok, "{o:?}"));
        live(op);
    }

    fn cursor(app: &App) -> Option<(Uuid, usize)> { app.live_view().cursor.map(|c| (c.item_id, c.slide)) }

    /// Runs what a frame would: change handlers, and making the overlays (whose `init` takes the keyboard).
    fn settle(op: &Operator) {
        slint::platform::update_timers_and_animations();
        let _ = find(op, "DialogShell::close-btn");
        let _ = find(op, "AskOverlay::ok");
        slint::platform::update_timers_and_animations();
    }

    fn press(op: &Operator, text: impl Into<SharedString>) {
        let text = text.into();
        op.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
        op.window().dispatch_event(WindowEvent::KeyReleased { text });
        settle(op);
    }

    fn key(op: &Operator, k: Key) { press(op, char::from(k)) }

    fn ask_up(op: &Operator) -> bool { find(op, "AskOverlay::ok").is_some() }

    fn confirm_cell(op: &Rc<Operator>) -> Rc<Cell<Option<bool>>> {
        let answer = Rc::new(Cell::new(None));
        let got = answer.clone();
        confirm(op, "Delete “Amazing Grace” from the library?", &strings::ok(), &strings::cancel(), false, move |ok| got.set(Some(ok)));
        settle(op);
        answer
    }

    #[test]
    fn choose_has_two_answers_and_a_way_out() {
        let app = test_app();
        let op = opened(&app);
        let got = Rc::new(Cell::new(None));
        let ask = |got: &Rc<Cell<Option<Option<bool>>>>| {
            let got = got.clone();
            ask::choose(&op, "Which?", "First", "Second", move |a| got.set(Some(a)));
        };
        ask(&got);
        settle(&op);
        key(&op, Key::Return);
        assert_eq!(got.take(), Some(Some(true)), "Enter takes the first");
        ask(&got);
        settle(&op);
        find(&op, "AskOverlay::other").unwrap().mock_single_click(PointerEventButton::Left);
        settle(&op);
        assert_eq!(got.take(), Some(Some(false)));
        ask(&got);
        settle(&op);
        key(&op, Key::Escape);
        assert_eq!(got.take(), Some(None), "Esc takes neither");
        ask(&got);
        settle(&op);
        find(&op, "AskOverlay::cancel").unwrap().mock_single_click(PointerEventButton::Left);
        settle(&op);
        assert_eq!(got.take(), Some(None));
        assert!(!ask_up(&op));
    }

    #[test]
    fn choose3_has_three_answers_and_a_greyed_third_says_why() {
        let app = test_app();
        let op = opened(&app);
        let got = Rc::new(Cell::new(None));
        let ask = |got: &Rc<Cell<Option<Option<usize>>>>, why: Option<&str>| {
            let got = got.clone();
            ask::choose3(&op, "Which?", ["First", "Second", "Third"], why, move |a| got.set(Some(a)));
        };
        ask(&got, None);
        settle(&op);
        key(&op, Key::Return);
        assert_eq!(got.take(), Some(Some(0)), "Enter takes the first");
        ask(&got, None);
        settle(&op);
        find(&op, "AskOverlay::other").unwrap().mock_single_click(PointerEventButton::Left);
        settle(&op);
        assert_eq!(got.take(), Some(Some(1)));
        ask(&got, None);
        settle(&op);
        find(&op, "AskOverlay::third").unwrap().mock_single_click(PointerEventButton::Left);
        settle(&op);
        assert_eq!(got.take(), Some(Some(2)));
        // Greyed: the click does nothing, the reason is shown, and Esc still answers.
        ask(&got, Some("Needs PowerPoint."));
        settle(&op);
        find(&op, "AskOverlay::third").unwrap().mock_single_click(PointerEventButton::Left);
        settle(&op);
        assert_eq!(got.take(), None);
        ask::answer_third(&op);
        assert_eq!(got.take(), None, "nor from Rust");
        assert_eq!(slint::Model::row_data(&op.ui.get_ask(), 0).unwrap().third_note, "Needs PowerPoint.");
        key(&op, Key::Escape);
        assert_eq!(got.take(), Some(None));
        assert!(!ask_up(&op));
    }

    #[test]
    fn a_plain_confirm_has_no_third_button() {
        let app = test_app();
        let op = opened(&app);
        confirm(&op, "Sure?", "OK", "Cancel", false, |_| {});
        settle(&op);
        assert!(find(&op, "AskOverlay::other").is_none());
        assert!(find(&op, "AskOverlay::third").is_none());
    }

    #[test]
    fn confirm_enter_is_ok_esc_is_cancel() {
        let app = test_app();
        let op = opened(&app);
        let answer = confirm_cell(&op);
        assert!(ask_up(&op));
        assert_eq!(op.state.borrow().asks, 1);
        key(&op, Key::Return);
        assert_eq!(answer.get(), Some(true));
        assert!(!ask_up(&op));
        assert_eq!(op.state.borrow().asks, 0);

        let answer = confirm_cell(&op);
        key(&op, Key::Escape);
        assert_eq!(answer.get(), Some(false));
        assert!(!ask_up(&op));

        let answer = confirm_cell(&op);
        find(&op, "AskOverlay::ok").unwrap().mock_single_click(PointerEventButton::Left);
        settle(&op);
        assert_eq!(answer.get(), Some(true), "the OK button");
    }

    #[test]
    fn prompt_returns_text_or_none() {
        let app = test_app();
        let op = opened(&app);
        let ask = |op: &Rc<Operator>| {
            let answer: Rc<RefCell<Option<Option<String>>>> = Rc::default();
            let got = answer.clone();
            prompt(op, "Name for the new service", "Service 1/2/2026", move |name| *got.borrow_mut() = Some(name));
            settle(op);
            answer
        };
        let answer = ask(&op);
        key(&op, Key::Return);
        assert_eq!(*answer.borrow(), Some(Some("Service 1/2/2026".to_string())), "the initial text, unchanged");

        let answer = ask(&op);
        for c in "Easter".chars() { press(&op, c) }
        key(&op, Key::Return);
        assert_eq!(*answer.borrow(), Some(Some("Easter".to_string())), "typing replaces the selected initial text");

        let answer = ask(&op);
        press(&op, "x");
        key(&op, Key::Escape);
        assert_eq!(*answer.borrow(), Some(None));
        assert_eq!(op.state.borrow().asks, 0);
    }

    #[test]
    fn esc_on_ask_cancels_only_the_ask() {
        let app = test_app();
        let op = opened(&app);
        op.open_dialog(DialogKind::Services);
        settle(&op);
        let answer = confirm_cell(&op);
        key(&op, Key::Escape);
        assert_eq!(answer.get(), Some(false));
        assert!(!ask_up(&op));
        assert_eq!(op.dialog(), Some(DialogKind::Services), "the dialog under it stays open");
        assert!(op.ui.get_dialog_open());
        key(&op, Key::Escape);
        assert_eq!(op.dialog(), None, "the dialog has the keyboard again");
        assert!(!op.ui.get_dialog_open());
    }

    #[test]
    fn right_arrow_with_only_a_confirm_open_does_nothing() {
        let app = test_app();
        let id = add_text(&app, "A", "a1\n\na2\n\na3");
        let op = opened(&app);
        show(&op, id, 0);
        let answer = confirm_cell(&op);
        key(&op, Key::RightArrow);
        key(&op, Key::RightArrow);
        assert_eq!(cursor(&app), Some((id, 0)));
        assert_eq!(answer.get(), None, "still waiting");
        key(&op, Key::Escape);
        key(&op, Key::RightArrow);
        assert_eq!(cursor(&app), Some((id, 1)), "the window's keys work again");
    }

    #[test]
    fn f1_inside_dialog_clears_and_dialog_stays_open() {
        let app = test_app();
        let id = add_text(&app, "A", "a1");
        let op = opened(&app);
        show(&op, id, 0);
        op.open_dialog(DialogKind::Add(AddTab::Song));
        settle(&op);
        key(&op, Key::F1);
        assert!(app.live_view().frame.slide.is_none(), "F1 cleared the screen");
        assert_eq!(op.dialog(), Some(DialogKind::Add(AddTab::Song)));
        assert!(op.ui.get_dialog_open());
    }

    #[test]
    fn esc_closes_dialog_and_refocuses_keys() {
        let app = test_app();
        let id = add_text(&app, "A", "a1\n\na2");
        let op = opened(&app);
        show(&op, id, 0);
        op.open_dialog(DialogKind::Phone);
        assert_eq!(op.ui.get_dialog_title(), "Remote");
        let closed = Rc::new(Cell::new(0));
        let seen = closed.clone();
        op.on_dialog_close(move |_| seen.set(seen.get() + 1));
        settle(&op);
        key(&op, Key::RightArrow);
        assert_eq!(cursor(&app), Some((id, 0)), "the dialog blocks the arrows");
        key(&op, Key::Escape);
        assert_eq!(op.dialog(), None);
        assert!(find(&op, "DialogShell::close-btn").is_none());
        assert_eq!(closed.get(), 1, "the close hook ran once");
        key(&op, Key::RightArrow);
        assert_eq!(cursor(&app), Some((id, 1)), "the keys have the keyboard again");
    }

    #[test]
    fn close_button_closes_and_open_swaps_in_place() {
        let app = test_app();
        let id = add_text(&app, "Welcome", "a1");
        let op = opened(&app);
        op.open_dialog(DialogKind::Add(AddTab::Song));
        let closed = Rc::new(Cell::new(0));
        let seen = closed.clone();
        op.on_dialog_close(move |_| seen.set(seen.get() + 1));
        op.open_dialog(DialogKind::ItemEdit(id));
        assert_eq!(op.ui.get_dialog_title(), "Welcome", "Item edit is titled with the item");
        assert_eq!(op.ui.get_dialog_kind(), "item-edit");
        assert!(!op.ui.get_dialog_wide());
        settle(&op);
        find(&op, "DialogShell::close-btn").unwrap().mock_single_click(PointerEventButton::Left);
        assert_eq!(op.dialog(), None);
        assert_eq!(closed.get(), 0, "a replaced dialog's close hook is dropped, as the web replaces `onclose`");
        op.open_dialog(DialogKind::Usage);
        assert!(op.ui.get_dialog_wide());
    }
}
