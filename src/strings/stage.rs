//! User-facing strings of the stage screen and its layouts.
//! Declared from `src/stage/mod.rs` with a `#[path]` line, like `strings/dialogs.rs`.
use crate::{tr, trn};

/// What the stage is called everywhere ("Stage layout", never "theme").
pub fn stage_layout() -> String { tr!("Stage layout") }

/// The built-in stage layouts.
pub fn classic() -> String { tr!("Classic") }
pub fn lyrics_only() -> String { tr!("Words only") }
pub fn band() -> String { tr!("Band") }
pub fn speaker() -> String { tr!("Speaker") }
pub fn clock_countdown() -> String { tr!("Clock and countdown") }
pub fn slides_notes() -> String { tr!("Slides and notes") }

/// Box kinds for the editor's Add menu, in `ElementKind` order (`presets::all_kinds`).
pub fn kind_names() -> [String; 14] {
    [
        tr!("Current slide"), tr!("Next slide"), tr!("Section"), tr!("Next section"), tr!("Item title"), tr!("Slides left"),
        tr!("Notes"), tr!("Clock"), tr!("Timer"), tr!("Video time left"), tr!("Message"), tr!("Text"),
        tr!("Next slide picture"), tr!("Shape"),
    ]
}
pub fn kind_help() -> [String; 14] {
    [
        tr!("the words on screen now"), tr!("the words coming next"), tr!("Verse, Chorus, Bridge…"), tr!("the next part of the song"),
        tr!("the live item's name"), tr!("“3 slides left”"), tr!("the slide's stage notes"), tr!("the time of day"), tr!("a countdown or count-up"),
        tr!("time left on the video or audio"), tr!("messages sent from the back"), tr!("words you type once"),
        tr!("the next slide as the room will see it"), tr!("a box, circle or line"),
    ]
}

/// N10: the shapes, in `ShapeKind::ALL` order.
pub fn shape_names() -> [String; 4] { [tr!("Box"), tr!("Rounded box"), tr!("Circle"), tr!("Line")] }

/// Slides that have no words of their own.
pub fn slide_picture() -> String { tr!("(slide picture)") }
pub fn video() -> String { tr!("(video)") }
pub fn picture() -> String { tr!("(picture)") }
pub fn audio() -> String { tr!("(audio)") }
pub fn logo() -> String { tr!("(logo)") }

pub fn nothing_live() -> String { tr!("Nothing live") }
pub fn end_of_service() -> String { tr!("End of service") }

/// Small captions above a box's words.
pub fn next() -> String { tr!("NEXT") }
/// N29: over a slide sent to the stage screen only.
pub fn stage_only() -> String { tr!("STAGE ONLY") }
pub fn next_section() -> String { tr!("NEXT SECTION") }
pub fn next_item(title: &str) -> String { tr!("NEXT · {title}", title = title) }

/// How many slides of the live item are still to come.
pub fn slides_left(n: usize) -> String {
    match n {
        0 => tr!("Last slide"),
        n => trn!("{n} slide left", "{n} slides left", n),
    }
}

/// Timer boxes.
pub fn timer_removed() -> String { tr!("Timer removed") }
pub fn paused(name: &str) -> String { tr!("{timer} · paused", timer = name) }

/// Saving the church's stage layouts.
pub fn layout_gone() -> String { tr!("That stage layout is gone.") }
pub fn builtin_locked() -> String { tr!("Built-in stage layouts can't be changed. Make a copy first.") }
pub fn name_empty() -> String { tr!("Give the stage layout a name.") }
pub fn name_taken(name: &str) -> String { tr!("There is already a stage layout called “{name}”.", name = name) }
pub fn too_many_boxes() -> String { tr!("A stage layout can have at most 24 boxes.") }

/// Asking before a layout is deleted (`refs::delete_question`).
pub fn delete_layout(name: &str) -> String { tr!("Delete “{name}”?", name = name) }
/// The whole question: `question` is `delete_layout`, `things` a list of what uses it, `what_happens` the
/// sentence(s) about them.
pub fn used_by(question: &str, things: &str, what_happens: &str) -> String {
    tr!("{question} It is used by {things}. {what_happens}.", question = question, things = things, what_happens = what_happens)
}
/// Lists of what uses a layout: two or three things.
pub fn list_two(first: &str, second: &str) -> String { tr!("{first} and {second}", first = first, second = second) }
pub fn list_three(first: &str, second: &str, third: &str) -> String {
    tr!("{first}, {second} and {third}", first = first, second = second, third = third)
}
/// What happens to items and the default, then what happens to macros, in one sentence.
pub fn two_effects(items: &str, macros: &str) -> String { tr!("{items_effect}; {macros_effect}", items_effect = items, macros_effect = macros) }
pub fn service_items(n: usize) -> String { trn!("{n} service item", "{n} service items", n) }
pub fn the_stage_default() -> String { tr!("the stage default") }
pub fn macros(n: usize) -> String { trn!("{n} macro", "{n} macros", n) }
/// December 4, 2026: a deleted stage default goes back to Automatic (`refs::clear_deleted`).
pub fn items_and_default_use_automatic() -> String { tr!("Items and the default will use Automatic") }
pub fn item_uses_default() -> String { tr!("That item will use the stage default") }
pub fn items_use_default() -> String { tr!("Those items will use the stage default") }
pub fn default_uses_automatic() -> String { tr!("The default will use Automatic") }
/// One of the layouts Automatic uses for songs, slide decks or everything else was deleted
/// (`auto::AutoLayouts::clear_deleted`). "Automatic" starts the sentence or follows a ";".
pub fn automatic_uses_usual() -> String { tr!("Automatic will use its usual layout there") }
/// After an items-and-default sentence, in `two_effects`.
pub fn macro_wont_run() -> String { tr!("the macro won't run until it is edited") }
pub fn macros_wont_run() -> String { tr!("the macros won't run until they are edited") }
/// On their own.
pub fn macro_wont_run_alone() -> String { tr!("The macro won't run until it is edited") }
pub fn macros_wont_run_alone() -> String { tr!("The macros won't run until they are edited") }

/// The stage layout editor (FEAT-3 spec §3.6).
pub fn editor_title() -> String { tr!("Stage layouts") }
pub fn new_layout_name() -> String { tr!("New stage layout") }
pub fn copy_name(name: &str) -> String { tr!("{name} copy", name = name) }
pub fn rename_title() -> String { tr!("Name of the stage layout") }
pub fn discard_question() -> String { tr!("Discard your changes to the stage layouts?") }
pub fn discard() -> String { tr!("Discard") }
pub fn keep_editing() -> String { tr!("Keep editing") }
pub fn delete() -> String { tr!("Delete") }
pub fn saved() -> String { tr!("Stage layouts saved.") }
/// After a layout is picked for the stage.
pub fn now_on_stage(name: &str) -> String { tr!("The stage shows “{name}”.", name = name) }

/// December 3, 2026: Automatic, the stage default that follows what is live (`stage::auto`).
pub fn automatic() -> String { tr!("Automatic") }
/// What Automatic chose: "Automatic · Band".
pub fn automatic_shows(layout: &str) -> String { tr!("Automatic · {layout}", layout = layout) }
/// The top bar's Layout menu: its first row when the stage default is a layout, not Automatic.
pub fn usual_layout(layout: &str) -> String { tr!("Usual · {layout}", layout = layout) }
/// After a layout is picked from the top bar for the live item.
pub fn on_stage_for_item(name: &str) -> String { tr!("The stage shows “{name}” until the next item.", name = name) }
/// A new Text box's words.
pub fn your_words() -> String { tr!("Your words here") }

/// Words the editor shows in each kind of box, in `ElementKind` order (`presets::all_kinds`).
pub fn sample_words() -> [String; 14] {
    [
        tr!("Amazing grace, how sweet the sound"), tr!("That saved a wretch like me"), tr!("Chorus"), tr!("Verse 2"),
        tr!("Amazing Grace"), slides_left(3), tr!("Slow down on the last line"), "9:41 AM".into(), "5:00".into(),
        "−2:05".into(), tr!("Last chorus"), String::new(), tr!("(picture of the next slide)"), String::new(),
    ]
}
