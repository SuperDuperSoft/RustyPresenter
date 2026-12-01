//! What the Keynote reader makes: a plain description of each shown slide, in Keynote's own units (points, top-left
//! origin, y down), with every style already resolved. It knows nothing of the app's designed slides; turning it
//! into those is a separate step, so the reader can be tested on its own and the mapping changed without touching
//! the file format code. Numbers here are always finite and clamped to sensible ranges.

/// A whole presentation.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Show {
    /// The slide size in points (1920 x 1080, 960 x 540 and 720 x 405 are common).
    pub size: Size,
    /// The shown slides in show order. Skipped slides are left out, as the PowerPoint reader leaves hidden ones out.
    pub slides: Vec<Slide>,
    /// How many skipped slides were left out.
    pub skipped: usize,
    /// Shown slides past `MAX_SLIDES`, or past the reader's work limit for one document, which were not read.
    pub left_out: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Size {
    pub w: f32,
    pub h: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

/// A box in slide points: its top-left corner and size, before any rotation.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// One slide.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Slide {
    /// Its place among the shown slides, from 1 (what a slide-number field shows).
    pub number: usize,
    /// The name of its master slide ("Title & Bullets", "Blank", ...), when it has one.
    pub master: Option<String>,
    /// What fills the slide behind everything. `None` means Keynote's default, white.
    pub background: Option<Fill>,
    /// Everything drawn on it, back to front: the master slide's own objects first, then the slide's.
    pub objects: Vec<Object>,
    /// The presenter notes as plain text, paragraphs on their own lines.
    pub notes: String,
    /// Whether the slide shows its number (the slide-number box is in `objects` only then).
    pub number_shown: bool,
}

/// One object on a slide.
#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    /// Where it is, before rotation. For a picture this is the whole picture; see `Picture::crop`.
    pub rect: Rect,
    /// Degrees clockwise about the box's middle, 0 to 360 (Keynote stores it counter-clockwise; this is turned).
    pub rotation: f32,
    pub flip_h: bool,
    pub flip_v: bool,
    /// Drawn from the master slide rather than the slide itself.
    pub from_master: bool,
    pub kind: ObjectKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ObjectKind {
    /// A text box, a placeholder or a shape: anything with an outline, a fill and maybe words.
    Shape(Shape),
    Picture(Picture),
    /// A straight line from one point to another, in slide points. Its stroke is not read yet.
    Line { from: Point, to: Point },
    /// A group's objects, their boxes as stored (relative to the group; no sample had a group to check this).
    Group(Vec<Object>),
    /// Not read yet: it can only be marked by its box.
    Table,
    Chart,
    Movie,
    /// An object of another type number, not read.
    Other(u32),
}

/// A text box, placeholder or shape.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    /// Which placeholder of the master it is, if any.
    pub placeholder: Option<Placeholder>,
    pub outline: Outline,
    /// Its fill; `None` is see-through. Kept for an outline that is `NotDrawable` too, which must then not be
    /// drawn as a filled box.
    pub fill: Option<Fill>,
    /// Its words; empty for a shape without any.
    pub paras: Vec<Para>,
    pub valign: VAlign,
    /// The space between the box edge and the words: left, top, right, bottom, in points.
    pub padding: [f32; 4],
    /// The words shrink to fit the box.
    pub shrink: bool,
    /// The box grows with its words (its height is not fixed).
    pub grows: bool,
    /// How many columns its words run in, 1 to `MAX_COLUMNS`; they fill the first column, then the next.
    pub columns: u8,
    /// The space between two columns in points (0 for one column). The columns share what is left of the box's
    /// width inside its padding equally.
    pub column_gap: f32,
}

/// The most columns a text box keeps; more would leave each too narrow for words.
pub const MAX_COLUMNS: u8 = 10;

impl Default for Shape {
    fn default() -> Self {
        Shape {
            placeholder: None,
            outline: Outline::Rect,
            fill: None,
            paras: Vec::new(),
            valign: VAlign::Top,
            padding: [0.0; 4],
            shrink: false,
            grows: false,
            columns: 1,
            column_gap: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placeholder {
    Title,
    Body,
    SlideNumber,
    Object,
    Other,
}

/// A shape's outline, as far as it can be drawn today.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Outline {
    /// A plain rectangle filling the box (every text box and placeholder seen).
    #[default]
    Rect,
    /// Any other path (a shape-library drawing, a star, an arrow): it cannot be drawn as it stands, and filling
    /// its box would draw a coloured rectangle that is not there.
    NotDrawable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VAlign {
    #[default]
    Top,
    Middle,
    Bottom,
}

/// A picture on a slide.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Picture {
    /// Its file inside the package's `Data/` folder (a bare, checked name). `None` when the file is not in the
    /// package; the picture can then only be marked.
    pub file: Option<String>,
    /// The part that shows, in slide points, when the picture is cropped (Keynote's mask). The picture itself is
    /// `Object::rect`, stretched to fill it.
    pub crop: Option<Rect>,
}

/// A fill for a slide background or a shape.
#[derive(Debug, Clone, PartialEq)]
pub enum Fill {
    Color(Color),
    Gradient(Gradient),
    Picture(PictureFill),
}

/// An sRGB colour with alpha, 0 to 255 each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Gradient {
    pub radial: bool,
    /// At least two stops, in order of `at`.
    pub stops: Vec<Stop>,
    /// The direction of a linear gradient in degrees, 0 to 360: 0 runs left to right, 90 bottom to top,
    /// 270 top to bottom (the first stop at the top).
    pub angle: f32,
    /// Where a radial gradient's first stop is, in the box: (0, 0) its top-left corner, (1, 1) its bottom-right,
    /// each 0 to 1. `None` when the file does not say (then the middle); always `None` for a linear one.
    pub centre: Option<(f32, f32)>,
    /// How far a radial gradient reaches to its last stop, as a share of the box's diagonal, 0.01 to 2 (a circle
    /// in points, not stretched with the box). `None` when the file does not say (then 0.5: from the middle to the
    /// corners); always `None` for a linear one.
    pub radius: Option<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Stop {
    pub color: Color,
    /// Where along the gradient, 0 to 1.
    pub at: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PictureFill {
    /// The file inside `Data/`; `None` when it is not in the package.
    pub file: Option<String>,
    pub fit: PictureFit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PictureFit {
    /// At its own size.
    Natural,
    Stretch,
    /// Repeated at its own size.
    Tile,
    /// Scaled to cover, cut at the edges.
    #[default]
    Fill,
    /// Scaled to fit inside.
    Fit,
}

/// A paragraph.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Para {
    /// Its words, split where the look changes. A line break inside the paragraph is `\n` in a run's text; a tab
    /// stays `\t` (underlined tabs are the blanks of fill-in songs). Capitals the style asks for are already applied.
    pub runs: Vec<Run>,
    pub align: Align,
    /// The list level, 0 to 8.
    pub level: u8,
    /// The bullet or number in front, as text ("•", "3.", "B)"), when it is a list.
    pub bullet: Option<String>,
    pub line: Option<LineSpacing>,
    /// Space above and below, in points.
    pub before: f32,
    pub after: f32,
    /// Indents in points: the whole paragraph from the left, the first line (relative), and from the right.
    pub indent: f32,
    pub first_indent: f32,
    pub right_indent: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Align {
    #[default]
    Left,
    Right,
    Center,
    Justify,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineSpacing {
    pub mode: LineMode,
    /// A multiple of the normal line for `Relative`, else points.
    pub amount: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineMode {
    Relative,
    AtLeast,
    Exactly,
    AtMost,
    /// The gap between lines, in points.
    Between,
}

/// A piece of a paragraph with one look.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Run {
    pub text: String,
    pub style: CharStyle,
}

/// The look of some words, resolved through Keynote's style chains. `None` means no style said.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CharStyle {
    /// The PostScript name Keynote stores ("ArialMT", "HelveticaNeue-Medium"); mapping it to an installed family
    /// is left to the caller.
    pub font: Option<String>,
    /// In points, 1 to 1000.
    pub size: Option<f32>,
    pub color: Option<Color>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
}

impl Shape {
    /// All its words as plain text, paragraphs on their own lines.
    pub fn text(&self) -> String {
        let paras: Vec<String> = self.paras.iter().map(|p| p.runs.iter().map(|r| r.text.as_str()).collect()).collect();
        paras.join("\n")
    }
}
