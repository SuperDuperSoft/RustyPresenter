//! Keynote's styles: colours, fills, and the chains of parent styles a look is inherited through. A property is set
//! when its field is present; when it is absent the next style up the chain decides. Chains are untrusted (a style
//! could name itself as its parent), so each walk keeps the ids it has seen and stops after `MAX_CHAIN` styles.
use super::model::{Align, CharStyle, Color, Fill, Gradient, LineMode, LineSpacing, PictureFill, PictureFit, Stop, VAlign, MAX_COLUMNS};
use super::proto::Msg;
use super::read::{ty, Doc};
use super::iwa::Object;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

/// Real chains are three or four styles long.
const MAX_CHAIN: usize = 32;
/// A gradient keeps at most this many stops.
const MAX_STOPS: usize = 64;
/// The largest font size, space or indent kept, in points.
const MAX_POINTS: f32 = 1000.0;
/// A font name longer than this is not a real one (Keynote stores PostScript names, at most 63 characters). Names
/// are copied into every run, so a huge one would multiply.
const MAX_FONT_NAME: usize = 128;
/// What resolving a look costs against the document's work budget, before the styles walked.
const LOOK_COST: u64 = 64;

/// Looks already resolved. A box of a thousand paragraphs, or a thousand boxes, ask for the same few styles again
/// and again; each chain is walked once.
#[derive(Default)]
pub(super) struct Cache {
    chars: RefCell<HashMap<(Option<u64>, Option<u64>), (CharStyle, Caps)>>,
    paras: RefCell<HashMap<Option<u64>, ParaLook>>,
}

/// What capitals a style asks for; applied to the text itself, because the app's runs have no such setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Caps {
    #[default]
    None,
    All,
    Small,
    Title,
}

/// Paragraph properties from a paragraph style chain.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct ParaLook {
    pub align: Align,
    pub line: Option<LineSpacing>,
    pub before: f32,
    pub after: f32,
    pub indent: f32,
    pub first_indent: f32,
    pub right_indent: f32,
}

/// How a text box lays out its words (`TSWP.ShapeStylePropertiesArchive`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct BoxLook {
    pub valign: VAlign,
    pub padding: [f32; 4],
    pub shrink: bool,
    /// 1 to `MAX_COLUMNS`.
    pub columns: u8,
    /// The space between two columns as a share of the width inside the padding; the gaps together take at most
    /// `MAX_GAPS` of it.
    pub column_gap: f32,
}

impl Default for BoxLook {
    fn default() -> Self {
        BoxLook { valign: VAlign::Top, padding: [0.0; 4], shrink: false, columns: 1, column_gap: 0.0 }
    }
}

/// The most of a text box's width its column gaps may take together.
const MAX_GAPS: f32 = 0.9;

/// `TSP.Color` as sRGB bytes: model 1 RGB (every sample), 2 CMYK, 3 white; alpha in field 6.
pub(super) fn color(m: Msg) -> Color {
    let f = |n: u32, d: f32| m.f32(n).unwrap_or(d).clamp(0.0, 1.0);
    let (r, g, b) = match m.u32(1).unwrap_or(1) {
        3 => (f(11, 0.0), f(11, 0.0), f(11, 0.0)),
        2 => {
            let k = 1.0 - f(10, 0.0);
            ((1.0 - f(7, 0.0)) * k, (1.0 - f(8, 0.0)) * k, (1.0 - f(9, 0.0)) * k)
        }
        _ => (f(3, 0.0), f(4, 0.0), f(5, 0.0)),
    };
    let byte = |v: f32| (v * 255.0).round() as u8;
    Color { r: byte(r), g: byte(g), b: byte(b), a: byte(f(6, 1.0)) }
}

/// A point or size value kept inside the range the app can use.
pub(super) fn points(v: Option<f32>) -> f32 {
    v.unwrap_or(0.0).clamp(-MAX_POINTS, MAX_POINTS)
}

impl Doc {
    /// The style `id`, then its parents, at most `MAX_CHAIN` and none twice. Each style is charged to the work
    /// budget by its size (its fields are walked by the caller); the chain ends when the budget does.
    pub(super) fn chain(&self, id: Option<u64>) -> Vec<Object<'_>> {
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        let mut next = id;
        while let Some(id) = next {
            if out.len() >= MAX_CHAIN || !seen.insert(id) {
                break;
            }
            let Some(o) = self.objs.get(id) else { break };
            if !self.charge(1 + Doc::bytes_cost(o.msg.0.len())) {
                break;
            }
            next = parent(o);
            out.push(o);
        }
        out
    }

    /// `TSD.FillArchive`: a colour, a gradient or a picture. `None` for no fill or one not read (animated backgrounds).
    pub(super) fn fill(&self, f: Msg) -> Option<Fill> {
        if let Some(c) = f.msg(1) {
            return Some(Fill::Color(color(c)));
        }
        if let Some(g) = f.msg(2) {
            return gradient(g);
        }
        let im = f.msg(3)?;
        let file = im.reference(6).and_then(|id| self.data_file(id));
        let fit = match im.u32(2) {
            Some(0) => PictureFit::Natural,
            Some(1) => PictureFit::Stretch,
            Some(2) => PictureFit::Tile,
            Some(4) => PictureFit::Fit,
            _ => PictureFit::Fill,
        };
        Some(Fill::Picture(PictureFill { file, fit }))
    }

    /// A shape's fill: the first `fill` along its style chain. Text box styles (`TSWP.ShapeStyleArchive`) keep the
    /// drawing properties one level down, in their `TSD.ShapeStyleArchive`.
    pub(super) fn shape_fill(&self, style: Option<u64>) -> Option<Fill> {
        for o in self.chain(style) {
            let tsd = if o.kind == ty::TSWP_SHAPE_STYLE { o.msg.msg(1) } else { Some(o.msg) };
            if let Some(f) = tsd.and_then(|m| m.msg(11)).and_then(|p| p.msg(1)) {
                return self.fill(f);
            }
        }
        None
    }

    /// A text box's padding, vertical alignment, shrink-to-fit and columns, each from the first style that sets it.
    pub(super) fn box_look(&self, style: Option<u64>) -> BoxLook {
        let mut look = BoxLook::default();
        let (mut valign, mut padding, mut shrink, mut columns) = (false, false, false, false);
        for o in self.chain(style).into_iter().filter(|o| o.kind == ty::TSWP_SHAPE_STYLE) {
            let Some(p) = o.msg.msg(11) else { continue };
            if let (false, Some(v)) = (valign, p.u32(2)) {
                look.valign = match v { 1 => VAlign::Middle, 2 => VAlign::Bottom, _ => VAlign::Top };
                valign = true;
            }
            if let (false, Some(pad)) = (padding, p.msg(6)) {
                look.padding = [1, 2, 3, 4].map(|n| points(pad.f32(n)).max(0.0));
                padding = true;
            }
            if let (false, Some(s)) = (shrink, p.bool(1)) {
                look.shrink = s;
                shrink = true;
            }
            once(&mut columns, p.msg(4), |c| (look.columns, look.column_gap) = text_columns(c));
        }
        look
    }

    /// A slide's background: the first fill along the slide's style chain, then along its master's.
    pub(super) fn background(&self, styles: &[Option<u64>]) -> Option<Fill> {
        for style in styles {
            for o in self.chain(*style) {
                if let Some(f) = o.msg.msg(11).and_then(|p| p.msg(1)) {
                    return self.fill(f);
                }
            }
        }
        None
    }

    /// The look of some words: the character style chain first, then the paragraph style chain's character
    /// properties; the first style that sets a property decides it. Also the capitals asked for.
    pub(super) fn char_look(&self, char_style: Option<u64>, para_style: Option<u64>) -> (CharStyle, Caps) {
        if let Some(look) = self.looks.chars.borrow().get(&(char_style, para_style)) {
            return look.clone();
        }
        let mut acc = CharAcc::default();
        if self.charge(LOOK_COST) {
            for o in self.chain(char_style).into_iter().chain(self.chain(para_style)) {
                if let Some(p) = o.msg.msg(11) {
                    acc.take(p);
                }
            }
        }
        let look = acc.finish();
        self.looks.chars.borrow_mut().insert((char_style, para_style), look.clone());
        look
    }

    /// A paragraph's alignment, spacing and indents from its paragraph style chain.
    pub(super) fn para_look(&self, para_style: Option<u64>) -> ParaLook {
        if let Some(look) = self.looks.paras.borrow().get(&para_style) {
            return *look;
        }
        let mut look = ParaLook::default();
        let mut set = [false; 7];
        let chain = if self.charge(LOOK_COST) { self.chain(para_style) } else { Vec::new() };
        for o in chain {
            let Some(p) = o.msg.msg(12) else { continue };
            once(&mut set[0], p.u32(1), |v| look.align = align(v));
            once(&mut set[1], p.msg(13), |m| look.line = line_spacing(m));
            once(&mut set[2], p.f32(21), |v| look.before = points(Some(v)).max(0.0));
            once(&mut set[3], p.f32(20), |v| look.after = points(Some(v)).max(0.0));
            once(&mut set[4], p.f32(11), |v| look.indent = points(Some(v)));
            once(&mut set[5], p.f32(7), |v| look.first_indent = points(Some(v)));
            once(&mut set[6], p.f32(19), |v| look.right_indent = points(Some(v)));
        }
        self.looks.paras.borrow_mut().insert(para_style, look);
        look
    }
}

/// Calls `apply` with `v` unless the property was set already, and marks it set.
fn once<T>(set: &mut bool, v: Option<T>, apply: impl FnOnce(T)) {
    if let (false, Some(v)) = (*set, v) {
        apply(v);
        *set = true;
    }
}

/// The parent of a style (`TSS.StyleArchive.parent`, field 3 of the style's `super`); text box styles keep their
/// `TSS.StyleArchive` one level deeper.
fn parent(o: Object) -> Option<u64> {
    let sup = o.msg.msg(1)?;
    let base = if o.kind == ty::TSWP_SHAPE_STYLE { sup.msg(1)? } else { sup };
    base.reference(3)
}

/// `TSWP.ColumnsArchive`: `1 equal_columns {1 count, 2 spacing}` or `2 non_equal_columns {1 count, 2 first width,
/// 3 others {1 width, 2 gap}}`. Widths and gaps are shares of the width inside the padding (checked against
/// Keynote's own picture of a two-column box: a gap of 0.05 as a share put the columns where it drew them, as
/// points it did not). Unequal columns (no sample) are read as equal ones with their average gap.
fn text_columns(c: Msg) -> (u8, f32) {
    let (count, gap) = if let Some(eq) = c.msg(1) {
        (eq.u64(1), eq.f32(2).unwrap_or(0.0))
    } else if let Some(ne) = c.msg(2) {
        let gaps: Vec<f32> = ne.msgs(3).take(usize::from(MAX_COLUMNS)).filter_map(|o| o.f32(2)).filter(|g| g.is_finite()).collect();
        (ne.u64(1), if gaps.is_empty() { 0.0 } else { gaps.iter().sum::<f32>() / gaps.len() as f32 })
    } else {
        (None, 0.0)
    };
    let count = count.unwrap_or(1).clamp(1, u64::from(MAX_COLUMNS)) as u8;
    if count == 1 || !gap.is_finite() {
        return (count, 0.0);
    }
    (count, gap.clamp(0.0, MAX_GAPS / f32::from(count - 1)))
}

fn align(v: u32) -> Align {
    match v {
        1 => Align::Right,
        2 => Align::Center,
        3 => Align::Justify,
        // 0 left and 4 natural (left for left-to-right text).
        _ => Align::Left,
    }
}

fn line_spacing(m: Msg) -> Option<LineSpacing> {
    let mode = match m.u32(1).unwrap_or(0) {
        1 => LineMode::AtLeast,
        2 => LineMode::Exactly,
        3 => LineMode::AtMost,
        4 => LineMode::Between,
        _ => LineMode::Relative,
    };
    let amount = match mode {
        LineMode::Relative => m.f32(2).unwrap_or(1.0).clamp(0.1, 10.0),
        _ => points(m.f32(2)).max(0.0),
    };
    Some(LineSpacing { mode, amount })
}

/// `TSD.GradientArchive`: its stops in order and its direction. One stop is a plain colour; none is no fill.
fn gradient(g: Msg) -> Option<Fill> {
    let mut stops: Vec<Stop> = g
        .msgs(2)
        .take(MAX_STOPS)
        .map(|s| Stop { color: s.msg(1).map(color).unwrap_or_default(), at: s.f32(2).unwrap_or(0.0).clamp(0.0, 1.0) })
        .collect();
    stops.sort_by(|a, b| a.at.total_cmp(&b.at));
    match stops.len() {
        0 => return None,
        1 => return Some(Fill::Color(stops[0].color)),
        _ => {}
    }
    let radial = g.u32(1) == Some(1);
    let (centre, radius) = if radial { radial_place(g) } else { (None, None) };
    Some(Fill::Gradient(Gradient { radial, stops, angle: gradient_angle(g), centre, radius }))
}

/// Where a radial gradient sits: its centre in box units and its reach as a share of the box's diagonal.
///
/// With an angle (field 5) the centre is where a linear gradient at that angle would start, worked out in a unit
/// square stretched to the box, and the circle reaches half the diagonal. Checked against Keynote's picture of the
/// one radial background in the samples (135 degrees): the first stop sits in the bottom-right corner and the last
/// is reached half the diagonal away, in every direction. A transform gradient (field 6: start, end and the size
/// they were given in) starts at its start point and reaches its end; no sample had one.
fn radial_place(g: Msg) -> (Option<(f32, f32)>, Option<f32>) {
    let (centre, radius) = if let Some(a) = g.msg(5).and_then(|m| m.f32(2)) {
        let (sin, cos) = a.sin_cos();
        let (dx, dy) = (cos, -sin);
        let reach = (dx.abs() + dy.abs()) / 2.0;
        ((0.5 - dx * reach, 0.5 - dy * reach), 0.5)
    } else if let Some(t) = g.msg(6) {
        let p = |n: u32| t.msg(n).map(|m| (m.f32(1).unwrap_or(0.0), m.f32(2).unwrap_or(0.0)));
        let (Some((x0, y0)), Some((x1, y1)), Some((w, h))) = (p(1), p(2), p(3)) else { return (None, None) };
        if !(w > 0.0 && h > 0.0) {
            return (None, None);
        }
        ((x0 / w, y0 / h), (x1 - x0).hypot(y1 - y0) / w.hypot(h))
    } else {
        return (None, None);
    };
    if !(centre.0.is_finite() && centre.1.is_finite() && radius.is_finite()) {
        return (None, None);
    }
    (Some((centre.0.clamp(0.0, 1.0), centre.1.clamp(0.0, 1.0))), Some(radius.clamp(0.01, 2.0)))
}

/// The direction in degrees: field 5 holds it in radians; a transform gradient (field 6) gives start and end points
/// instead, in y-down space.
fn gradient_angle(g: Msg) -> f32 {
    let radians = if let Some(a) = g.msg(5).and_then(|m| m.f32(2)) {
        a
    } else if let Some(t) = g.msg(6) {
        let p = |n: u32| t.msg(n).map(|m| (m.f32(1).unwrap_or(0.0), m.f32(2).unwrap_or(0.0))).unwrap_or_default();
        let ((x0, y0), (x1, y1)) = (p(1), p(2));
        if x0 == x1 && y0 == y1 { 0.0 } else { (y0 - y1).atan2(x1 - x0) }
    } else {
        0.0
    };
    let deg = radians.to_degrees().rem_euclid(360.0);
    if deg.is_finite() && deg < 360.0 { deg } else { 0.0 }
}

/// Character properties gathered along a chain, first value wins.
#[derive(Default)]
struct CharAcc {
    bold: Option<bool>,
    italic: Option<bool>,
    size: Option<f32>,
    font: Option<Option<String>>,
    color: Option<Option<Color>>,
    underline: Option<bool>,
    strike: Option<bool>,
    caps: Option<Caps>,
}

impl CharAcc {
    /// `TSWP.CharacterStylePropertiesArchive`: 1 bold, 2 italic, 3 size, 4/5 font (null flag, name), 6/7 colour
    /// (null flag, colour), 11 underline, 12 strike, 13 capitals.
    fn take(&mut self, p: Msg) {
        self.bold = self.bold.or(p.bool(1));
        self.italic = self.italic.or(p.bool(2));
        self.size = self.size.or(p.f32(3).map(|s| s.clamp(1.0, MAX_POINTS)));
        if self.font.is_none() && (p.has(4) || p.has(5)) {
            self.font = Some(if p.bool(4) == Some(true) { None } else { font_name(p.bytes(5)) });
        }
        if self.color.is_none() && (p.has(6) || p.has(7)) {
            self.color = Some(if p.bool(6) == Some(true) { None } else { p.msg(7).map(color) });
        }
        self.underline = self.underline.or(p.u32(11).map(|v| v != 0));
        self.strike = self.strike.or(p.u32(12).map(|v| v != 0));
        self.caps = self.caps.or(p.u32(13).map(|v| match v { 1 => Caps::All, 2 => Caps::Small, 3 => Caps::Title, _ => Caps::None }));
    }

    fn finish(self) -> (CharStyle, Caps) {
        let style = CharStyle {
            font: self.font.flatten(),
            size: self.size,
            color: self.color.flatten(),
            bold: self.bold.unwrap_or(false),
            italic: self.italic.unwrap_or(false),
            underline: self.underline.unwrap_or(false),
            strike: self.strike.unwrap_or(false),
        };
        (style, self.caps.unwrap_or_default())
    }
}

/// A font name as stored, when it could be one: not empty, not longer than `MAX_FONT_NAME` (checked on the bytes,
/// before anything is copied) and without control characters. Anything else means no font, so the theme's is used.
fn font_name(bytes: Option<&[u8]>) -> Option<String> {
    let b = bytes.filter(|b| !b.is_empty() && b.len() <= MAX_FONT_NAME)?;
    Some(String::from_utf8_lossy(b).into_owned()).filter(|s| !s.chars().any(char::is_control))
}

#[cfg(test)]
mod tests {
    use super::super::proto::write as pb;
    use super::*;

    #[test]
    fn font_names_too_long_or_with_control_characters_are_no_font() {
        fn take(name: &[u8]) -> Option<String> {
            let props = pb::bytes(5, name);
            let mut acc = CharAcc::default();
            acc.take(Msg(&props));
            acc.finish().0.font
        }
        assert_eq!(take(b"ArialMT").as_deref(), Some("ArialMT"));
        assert_eq!(take(&[b'A'; MAX_FONT_NAME]).map(|s| s.len()), Some(MAX_FONT_NAME));
        assert_eq!(take(&vec![b'A'; 1 << 20]), None, "a 1 MB name");
        assert_eq!(take(b"Arial\nMT"), None);
        assert_eq!(take(b""), None);
    }

    #[test]
    fn colours_read_in_every_model() {
        let rgb = [pb::int(1, 1), pb::float(3, 1.0), pb::float(4, 0.5), pb::float(5, 0.0)].concat();
        assert_eq!(color(Msg(&rgb)), Color { r: 255, g: 128, b: 0, a: 255 });
        let white = [pb::int(1, 3), pb::float(11, 0.2), pb::float(6, 0.5)].concat();
        assert_eq!(color(Msg(&white)), Color { r: 51, g: 51, b: 51, a: 128 });
        let cmyk = [pb::int(1, 2), pb::float(7, 1.0), pb::float(10, 0.0)].concat();
        assert_eq!(color(Msg(&cmyk)), Color { r: 0, g: 255, b: 255, a: 255 });
        // Out of range and not-a-number values are clamped or left at their default.
        let wild = [pb::float(3, 7.0), pb::float(4, -2.0), pb::float(5, f32::NAN)].concat();
        assert_eq!(color(Msg(&wild)), Color { r: 255, g: 0, b: 0, a: 255 });
    }

    #[test]
    fn gradients_keep_their_stops_in_order_and_their_angle() {
        let stop = |at: f32, r: f32| pb::bytes(2, &[pb::bytes(1, &[pb::float(3, r), pb::float(6, 1.0)].concat()), pb::float(2, at)].concat());
        let angle = pb::bytes(5, &pb::float(2, 3.0 * std::f32::consts::FRAC_PI_2));
        let g = [pb::int(1, 0), stop(1.0, 1.0), stop(0.0, 0.0), angle].concat();
        let Some(Fill::Gradient(g)) = gradient(Msg(&g)) else { panic!() };
        assert!(!g.radial);
        assert_eq!(g.stops.iter().map(|s| s.at).collect::<Vec<_>>(), [0.0, 1.0]);
        assert_eq!(g.stops[0].color.r, 0);
        assert!((g.angle - 270.0).abs() < 0.01, "{}", g.angle);
        assert_eq!((g.centre, g.radius), (None, None), "a linear gradient has no centre");
        // One stop is a colour, none is nothing.
        assert!(matches!(gradient(Msg(&stop(0.5, 1.0))), Some(Fill::Color(_))));
        assert_eq!(gradient(Msg(&[])), None);
    }

    #[test]
    fn radial_gradients_sit_where_their_angle_or_transform_puts_them() {
        let stops = [0.0, 1.0].map(|at| pb::bytes(2, &[pb::bytes(1, &pb::float(3, at)), pb::float(2, at)].concat())).concat();
        let read = |extra: Vec<u8>| {
            let Some(Fill::Gradient(g)) = gradient(Msg(&[pb::int(1, 1), stops.clone(), extra].concat())) else { panic!() };
            assert!(g.radial);
            (g.centre, g.radius)
        };
        let angle = |deg: f32| pb::bytes(5, &pb::float(2, deg.to_radians()));
        let near = |(c, r): (Option<(f32, f32)>, Option<f32>), want: (f32, f32)| {
            let (x, y) = c.unwrap();
            assert!((x - want.0).abs() < 1e-4 && (y - want.1).abs() < 1e-4, "{x} {y}");
            assert_eq!(r, Some(0.5));
        };
        // 135 degrees (sample-b's background): the first stop in the bottom-right corner.
        near(read(angle(135.0)), (1.0, 1.0));
        near(read(angle(0.0)), (0.0, 0.5));
        near(read(angle(270.0)), (0.5, 0.0));
        // Neither an angle nor a transform: the file does not say.
        assert_eq!(read(vec![]), (None, None));
        // A transform gradient: its start point over the size, its length over the diagonal.
        let pt = |n: u32, x: f32, y: f32| pb::bytes(n, &[pb::float(1, x), pb::float(2, y)].concat());
        let t = pb::bytes(6, &[pt(1, 30.0, 40.0), pt(2, 30.0, 140.0), pt(3, 300.0, 400.0)].concat());
        let (c, r) = read(t);
        assert_eq!(c, Some((0.1, 0.1)));
        assert!((r.unwrap() - 0.2).abs() < 1e-6);
        // Out of range, a zero size and not-a-number are clamped or dropped.
        let far = pb::bytes(6, &[pt(1, -900.0, 9e9), pt(2, 9e30, 0.0), pt(3, 1.0, 1.0)].concat());
        assert_eq!(read(far), (Some((0.0, 1.0)), Some(2.0)));
        let flat = pb::bytes(6, &[pt(1, 1.0, 1.0), pt(2, 2.0, 2.0), pt(3, 0.0, 10.0)].concat());
        assert_eq!(read(flat), (None, None));
        assert_eq!(read(pb::bytes(5, &pb::float(2, f32::NAN))), (None, None));
    }

    #[test]
    fn text_columns_keep_their_count_and_share_of_gap() {
        let eq = |n: u64, gap: f32| pb::bytes(1, &[pb::int(1, n), pb::float(2, gap)].concat());
        assert_eq!(text_columns(Msg(&eq(2, 0.05))), (2, 0.05));
        assert_eq!(text_columns(Msg(&eq(1, 0.05))), (1, 0.0), "one column has no gap");
        assert_eq!(text_columns(Msg(&eq(0, 0.05))), (1, 0.0));
        assert_eq!(text_columns(Msg(&eq(1 << 40, 0.01))), (MAX_COLUMNS, 0.01));
        assert_eq!(text_columns(Msg(&eq(3, 0.8))), (3, MAX_GAPS / 2.0), "gaps leave room for words");
        assert_eq!(text_columns(Msg(&eq(2, -1.0))), (2, 0.0));
        assert_eq!(text_columns(Msg(&eq(2, f32::NAN))), (2, 0.0));
        assert_eq!(text_columns(Msg(&[])), (1, 0.0));
        let other = |gap: f32| pb::bytes(3, &[pb::float(1, 0.3), pb::float(2, gap)].concat());
        let unequal = pb::bytes(2, &[pb::int(1, 3), pb::float(2, 0.3), other(0.02), other(0.04)].concat());
        let (n, gap) = text_columns(Msg(&unequal));
        assert_eq!(n, 3);
        assert!((gap - 0.03).abs() < 1e-6);
    }
}
