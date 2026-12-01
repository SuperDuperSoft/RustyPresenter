//! From a `.key` zip to the plain model: every `Index/*.iwa` into one table of objects, then the show, its slide
//! tree in show order, and each slide's master objects, own objects, background and notes. File names inside
//! `Index/` mean nothing; everything is found by object id, and every id is untrusted: a missing object or field
//! leaves that one thing out, and every walk that follows ids (the slide tree, groups, style parents) keeps the ids
//! it has seen and a depth or count limit, so a crafted file can neither loop nor recurse without end. One work
//! limit covers the whole read, so a box or slide that a crafted file names thousands of times cannot multiply it.
use super::iwa::{Object as Obj, Objects, TooBig, MAX_UNPACKED};
use super::model::{Align, Object, ObjectKind, Outline, Para, Picture, Placeholder, Point, Rect, Shape, Show, Size, Slide};
use super::proto::Msg;
use super::{style, text, ReadError};
use crate::import::notes::Package;
use crate::import::sniff::MAX_PART;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufReader, Read, Seek};
use std::path::Path;

/// Keynote's type numbers for the objects read (its `TSPRegistry`; the same in Keynote 10.2 to 14.5, checked on
/// files from Keynote 12 to 14).
pub(super) mod ty {
    pub const DOCUMENT: u32 = 1;
    pub const SHOW: u32 = 2;
    pub const SLIDE_NODE: u32 = 4;
    pub const SLIDE: u32 = 5;
    pub const TEMPLATE_SLIDE: u32 = 6;
    pub const PLACEHOLDER: u32 = 7;
    pub const PLACEHOLDER_2: u32 = 12;
    pub const NOTE: u32 = 15;
    pub const STORAGE: u32 = 2001;
    pub const STORAGE_2: u32 = 2005;
    pub const SHAPE_INFO: u32 = 2011;
    pub const LIST_STYLE: u32 = 2023;
    pub const TSWP_SHAPE_STYLE: u32 = 2025;
    pub const NUMBER_ATTACHMENT: u32 = 2043;
    pub const SHAPE: u32 = 3004;
    pub const IMAGE: u32 = 3005;
    pub const MASK: u32 = 3006;
    pub const MOVIE: u32 = 3007;
    pub const GROUP: u32 = 3008;
    pub const CHART: u32 = 5000;
    pub const TABLE: u32 = 6000;
    pub const PACKAGE_METADATA: u32 = 11006;
}

const SLIDES: &[u32] = &[ty::SLIDE, ty::TEMPLATE_SLIDE];
const PLACEHOLDERS: &[u32] = &[ty::PLACEHOLDER, ty::PLACEHOLDER_2];

/// Everything read out of the zip (the `.iwa` files and later the pictures) together, as for a PowerPoint file.
const BUDGET: u64 = 1 << 30;
/// The most shown slides read; any more are counted in `Show::left_out`.
pub const MAX_SLIDES: usize = 1_000;
/// The slide tree: how deep indented slides go, and how many nodes are visited at most.
const MAX_DEPTH: usize = 16;
const MAX_NODES: usize = 10_000;
/// The most objects read for one slide (its master's included, groups' children included).
const MAX_SLIDE_OBJECTS: usize = 1_000;
/// Groups inside groups go at most this deep.
const MAX_GROUP_DEPTH: usize = 8;
/// A shape outline with more elements than this is not looked at (it is not a plain rectangle).
const MAX_PATH: usize = 64;
/// Coordinates and sizes are kept within this many points.
const MAX_COORD: f32 = 100_000.0;
/// A `Data/` file name longer than this is not Keynote's.
const MAX_NAME: usize = 255;
/// The work one whole document may cost, in rough units (a byte of a message walked costs 1/16, a character of
/// text kept 1, a run 64, an object visit 64). The per-box and per-slide limits do not stop a crafted file from
/// pointing a thousand slides at one huge text box; this does. A 1,000-slide deck of songs costs about a third.
const MAX_WORK: u64 = 32_000_000;
/// What reading one object costs, before its bytes.
const VISIT: u64 = 64;

/// The pictures and other files of the package, read on demand and charged to the same budget as the objects.
pub struct Media<R> {
    pkg: Package<R>,
}

impl<R: Read + Seek> Media<R> {
    /// The bytes of `Data/<name>` (a name from the model), at most `MAX_PART`.
    pub fn bytes(&mut self, name: &str) -> Option<Vec<u8>> {
        self.bytes_max(name, MAX_PART)
    }

    /// The bytes of `Data/<name>`, at most `max` (a video may be larger than a picture). `None` for a name that
    /// could reach outside `Data/`.
    pub fn bytes_max(&mut self, name: &str, max: u64) -> Option<Vec<u8>> {
        if !name_ok(name) {
            return None;
        }
        self.pkg.bytes_max(&format!("Data/{name}"), max)
    }
}

/// Reads a Keynote file (Keynote 6 and later, the single-file zip form).
pub fn read<R: Read + Seek>(r: R) -> Result<(Show, Media<R>), ReadError> {
    let mut pkg = Package::open(r).ok_or(ReadError::NotKeynote)?.with_budget(BUDGET);
    let doc = Doc::load(&mut pkg)?;
    let show = doc.show()?;
    Ok((show, Media { pkg }))
}

/// Reads the Keynote file at `path` (see `read`).
pub fn read_path(path: &Path) -> Result<(Show, Media<BufReader<File>>), ReadError> {
    let f = File::open(path).map_err(|e| {
        eprintln!("Keynote file could not be opened: {e}");
        ReadError::Unreadable
    })?;
    read(BufReader::new(f))
}

/// A `Data/` file name that is safe to look up: one plain name, no folders, nothing that could climb out.
pub(super) fn name_ok(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_NAME
        && !name.contains(['/', '\\', ':', '\0'])
        && !name.contains("..")
        && !name.chars().any(char::is_control)
}

/// The document's objects and where its data (pictures) are.
pub(super) struct Doc {
    pub objs: Objects,
    /// Data id → file name inside `Data/`; `None` when the file is not in the package.
    data: HashMap<u64, Option<String>>,
    /// The work left of `MAX_WORK`; once it is 0 everything still to read is left out.
    work: Cell<u64>,
    /// Text boxes and list styles read once, however many slides share them.
    pub text: text::Cache,
    /// Looks resolved once per style.
    pub looks: style::Cache,
}

/// What one slide's objects share while they are read.
struct Ctx {
    number: usize,
    from_master: bool,
    seen: HashSet<u64>,
    count: usize,
}

impl Doc {
    fn load<R: Read + Seek>(pkg: &mut Package<R>) -> Result<Doc, ReadError> {
        let names: Vec<String> = pkg.names().map(str::to_string).collect();
        let lower: Vec<String> = names.iter().map(|n| n.to_ascii_lowercase()).collect();
        // A password-protected file keeps a password hint and its objects are encrypted.
        if lower.iter().any(|n| n.ends_with(".iwph")) {
            return Err(ReadError::Password);
        }
        let mut iwa: Vec<&String> = names.iter().zip(&lower).filter(|(_, l)| l.starts_with("index/") && l.ends_with(".iwa")).map(|(n, _)| n).collect();
        if iwa.is_empty() {
            // Keynote 6 (2013-2015) could keep the objects in a zip inside the zip; that form is not read.
            return Err(if lower.iter().any(|n| n == "index.zip") { ReadError::TooOld } else { ReadError::NotKeynote });
        }
        iwa.sort();
        let mut objs = Objects::new(MAX_UNPACKED);
        for name in iwa {
            if let Some(bytes) = pkg.bytes(name) {
                objs.add_iwa(&bytes).map_err(|TooBig| ReadError::TooBig)?;
            }
        }
        let files: HashSet<&str> = lower.iter().filter_map(|n| n.strip_prefix("data/")).collect();
        let data = data_names(&objs, &files);
        Ok(Doc { objs, data, work: Cell::new(MAX_WORK), text: Default::default(), looks: Default::default() })
    }

    /// Charges `n` to the document's work budget; false (and nothing left from then on) when it runs out.
    pub(super) fn charge(&self, n: u64) -> bool {
        let left = self.work.get();
        self.work.set(left.saturating_sub(n));
        left >= n
    }

    /// The work of walking a message of `len` bytes.
    pub(super) fn bytes_cost(len: usize) -> u64 {
        len as u64 / 16
    }

    /// The file inside `Data/` that data id `id` is, when it is in the package.
    pub(super) fn data_file(&self, id: u64) -> Option<String> {
        self.data.get(&id).cloned().flatten()
    }

    fn show(&self) -> Result<Show, ReadError> {
        let document = self.objs.of_kind(ty::DOCUMENT).into_iter().next().ok_or(ReadError::NotKeynote)?;
        let show = document.msg.reference(2).and_then(|id| self.objs.get_kind(id, &[ty::SHOW])).ok_or(ReadError::NotKeynote)?;
        let size = show.msg.msg(4);
        let side = |n: u32, d: f32| size.and_then(|s| s.f32(n)).filter(|v| *v >= 1.0).map_or(d, |v| v.min(MAX_COORD));
        let mut out = Show { size: Size { w: side(1, 1920.0), h: side(2, 1080.0) }, ..Show::default() };
        let mut seen = HashSet::new();
        for node in self.slide_nodes(show.msg) {
            let Some(slide) = node.msg.reference(2).and_then(|id| self.objs.get_kind(id, SLIDES)) else { continue };
            // Keynote gives each slide one node; a slide that more nodes name is read once.
            if !seen.insert(slide.id) {
                continue;
            }
            if node.msg.bool(4) == Some(true) {
                out.skipped += 1;
            } else if out.slides.len() >= MAX_SLIDES || !self.charge(self.slide_cost(slide)) {
                out.left_out += 1;
            } else {
                let number = out.slides.len() + 1;
                out.slides.push(self.slide(node.msg, slide, number));
            }
        }
        Ok(out)
    }

    /// What reading a slide costs before its objects: the slide's and its master's messages are each walked a few
    /// times (drawing order, tags, name, style), and every slide walks its master again.
    fn slide_cost(&self, slide: Obj) -> u64 {
        let master = slide.msg.reference(17).and_then(|id| self.objs.get(id)).map_or(0, |m| m.msg.0.len());
        VISIT + 4 * Doc::bytes_cost(slide.msg.0.len() + master)
    }

    /// The slide nodes in show order: each top-level node, then its indented children, depth first.
    fn slide_nodes(&self, show: Msg) -> Vec<Obj<'_>> {
        let roots: Vec<u64> = show.msg(3).map(|t| t.references(2).take(MAX_NODES).collect()).unwrap_or_default();
        let mut stack: Vec<(u64, usize)> = roots.into_iter().rev().map(|id| (id, 1)).collect();
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        while let Some((id, depth)) = stack.pop() {
            if out.len() >= MAX_NODES {
                break;
            }
            if !seen.insert(id) {
                continue;
            }
            let Some(node) = self.objs.get_kind(id, &[ty::SLIDE_NODE]) else { continue };
            out.push(node);
            if depth < MAX_DEPTH {
                let room = MAX_NODES.saturating_sub(stack.len());
                let kids: Vec<u64> = node.msg.references(1).take(room).collect();
                stack.extend(kids.into_iter().rev().map(|k| (k, depth + 1)));
            }
        }
        out
    }

    /// One slide: its master's own objects (not its placeholders, and not the objects each slide keeps a copy of),
    /// then its own objects back to front. A placeholder that is hidden is missing from the drawing order, so the
    /// order decides what shows; the slide-number box shows only when the slide says so.
    fn slide(&self, node: Msg, slide: Obj, number: usize) -> Slide {
        let sm = slide.msg;
        let master = sm.reference(17).filter(|id| *id != slide.id).and_then(|id| self.objs.get_kind(id, SLIDES));
        let number_shown = node.bool(18).unwrap_or(false);
        let mut cx = Ctx { number, from_master: true, seen: HashSet::from([slide.id]), count: 0 };
        let mut objects = Vec::new();
        if let Some(m) = master {
            cx.seen.insert(m.id);
            let copied: HashSet<u64> = m.msg.msgs(28).filter_map(|e| e.reference(2)).take(MAX_SLIDE_OBJECTS).collect();
            for id in z_order(m.msg) {
                let placeholder = self.objs.get(id).is_some_and(|o| PLACEHOLDERS.contains(&o.kind));
                if !placeholder && !copied.contains(&id) {
                    objects.extend(self.object(id, &mut cx, 0));
                }
            }
        }
        cx.from_master = false;
        let number_box = sm.reference(20);
        for id in z_order(sm) {
            if Some(id) != number_box || number_shown {
                objects.extend(self.object(id, &mut cx, 0));
            }
        }
        Slide {
            number,
            master: master.and_then(|m| m.msg.string(10)).map(|s| s.chars().take(200).collect()),
            background: self.background(&[sm.reference(1), master.and_then(|m| m.msg.reference(1))]),
            objects,
            notes: self.notes(sm),
            number_shown,
        }
    }

    /// `KN.SlideArchive.27` → `KN.NoteArchive` → its text.
    fn notes(&self, sm: Msg) -> String {
        let note = sm.reference(27).and_then(|id| self.objs.get_kind(id, &[ty::NOTE]));
        note.map(|n| text::plain(self, n.msg.reference(1))).unwrap_or_default()
    }

    /// One drawable object; `None` for an object already drawn on this slide, one past the limit, one that is not
    /// there, or one that shows nothing. Every visit counts against the limits, kept or not, so objects that show
    /// nothing cannot be read without end.
    fn object(&self, id: u64, cx: &mut Ctx, depth: usize) -> Option<Object> {
        if cx.count >= MAX_SLIDE_OBJECTS || !cx.seen.insert(id) {
            return None;
        }
        cx.count += 1;
        let o = self.objs.get(id)?;
        if !self.charge(VISIT + Doc::bytes_cost(o.msg.0.len())) {
            return None;
        }
        let m = o.msg;
        let obj = match o.kind {
            ty::PLACEHOLDER | ty::PLACEHOLDER_2 => self.shape_info(m.msg(1)?, Some(placeholder(m.u32(2))), cx),
            ty::SHAPE_INFO => self.shape_info(m, None, cx),
            ty::SHAPE => self.shape(m, Vec::new(), None),
            ty::IMAGE => self.picture(m),
            ty::GROUP => self.group(m, cx, depth),
            ty::TABLE => boxed(m.msg(1), ObjectKind::Table),
            ty::CHART => boxed(m.msg(1), ObjectKind::Chart),
            ty::MOVIE => boxed(m.msg(1), ObjectKind::Movie),
            kind => boxed(m.msg(1), ObjectKind::Other(kind)),
        }?;
        Some(Object { from_master: cx.from_master, ..obj })
    }

    /// `TSWP.ShapeInfoArchive`: a shape (field 1) with words (field 4).
    fn shape_info(&self, si: Msg, placeholder: Option<Placeholder>, cx: &Ctx) -> Option<Object> {
        let paras = text::paragraphs(self, si.reference(4), cx.number);
        self.shape(si.msg(1)?, paras, placeholder)
    }

    /// `TSD.ShapeArchive`: 1 drawable, 2 style, 3 outline. An empty box without a fill shows nothing and is left
    /// out; an empty two-point path is a line.
    fn shape(&self, shape: Msg, paras: Vec<Para>, placeholder: Option<Placeholder>) -> Option<Object> {
        let geo = geometry(shape.msg(1))?;
        let path = path_of(shape.msg(3));
        let style = shape.reference(2);
        let blank = text::is_blank(&paras);
        let mut rect = geo.rect;
        if let Some(n) = path.natural {
            // A box sized by its words keeps 0 x 0; its last laid-out size is in the path.
            if rect.w <= 0.0 { rect.w = n.w; }
            if rect.h <= 0.0 { rect.h = n.h; }
        }
        let base = Object { rect, rotation: geo.rotation, flip_h: path.flip_h, flip_v: path.flip_v, from_master: false, kind: ObjectKind::Other(0) };
        if let (true, PathKind::Line(a, b)) = (blank, path.kind) {
            let (from, to) = (path.to_slide(a, rect), path.to_slide(b, rect));
            return Some(Object { kind: ObjectKind::Line { from, to }, ..base });
        }
        let fill = self.shape_fill(style);
        if blank && fill.is_none() {
            return None;
        }
        if !geo.width_fixed && !blank {
            // A box as wide as its words keeps the point its alignment hangs from (approximate; one sample was off).
            match paras.first().map(|p| p.align) {
                Some(Align::Center) => rect.x -= rect.w / 2.0,
                Some(Align::Right) => rect.x -= rect.w,
                _ => {}
            }
        }
        let look = self.box_look(style);
        let outline = if path.kind == PathKind::Rect { Outline::Rect } else { Outline::NotDrawable };
        // Column gaps are stored as a share of the width inside the padding.
        let inner = (rect.w - look.padding[0] - look.padding[2]).max(0.0);
        let column_gap = if look.columns > 1 { style::points(Some(look.column_gap * inner)).max(0.0) } else { 0.0 };
        let shape = Shape {
            placeholder,
            outline,
            fill,
            paras,
            valign: look.valign,
            padding: look.padding,
            shrink: look.shrink,
            grows: !geo.height_fixed,
            columns: look.columns,
            column_gap,
        };
        Some(Object { rect: Rect { x: coord(rect.x), ..rect }, kind: ObjectKind::Shape(shape), ..base })
    }

    /// `TSD.ImageArchive`: 1 drawable, 11 the picture's data, 5 its crop (a mask whose box is relative to the
    /// picture's top-left).
    fn picture(&self, m: Msg) -> Option<Object> {
        let geo = geometry(m.msg(1))?;
        let file = m.reference(11).and_then(|id| self.data_file(id));
        let mask = m.reference(5).and_then(|id| self.objs.get_kind(id, &[ty::MASK]));
        let crop = mask.and_then(|k| geometry(k.msg.msg(1))).map(|g| Rect { x: coord(geo.rect.x + g.rect.x), y: coord(geo.rect.y + g.rect.y), ..g.rect });
        Some(Object { rect: geo.rect, rotation: geo.rotation, flip_h: false, flip_v: false, from_master: false, kind: ObjectKind::Picture(Picture { file, crop }) })
    }

    /// `TSD.GroupArchive`: 1 drawable, 2 children.
    fn group(&self, m: Msg, cx: &mut Ctx, depth: usize) -> Option<Object> {
        let geo = geometry(m.msg(1))?;
        let mut children = Vec::new();
        if depth < MAX_GROUP_DEPTH {
            let ids: Vec<u64> = m.references(2).take(MAX_SLIDE_OBJECTS).collect();
            for id in ids {
                children.extend(self.object(id, cx, depth + 1));
            }
        }
        Some(Object { rect: geo.rect, rotation: geo.rotation, flip_h: false, flip_v: false, from_master: false, kind: ObjectKind::Group(children) })
    }
}

/// `TSP.PackageMetadata`: data id → its file inside `Data/`. Field 4 is the file name; when it is missing the name
/// is built from the preferred name as Keynote does (`photo.jpg`, id 7 → `photo-7.jpg`); when it is empty the file
/// was left out of the package. Unsafe names and names with no file count as not there.
fn data_names(objs: &Objects, files: &HashSet<&str>) -> HashMap<u64, Option<String>> {
    let mut out = HashMap::new();
    for meta in objs.of_kind(ty::PACKAGE_METADATA) {
        for info in meta.msg.msgs(4) {
            let Some(id) = info.u64(1) else { continue };
            let name = match info.string(4) {
                Some(name) => name,
                None => built_name(&info.string(3).unwrap_or_default(), id),
            };
            let there = name_ok(&name) && files.contains(name.to_ascii_lowercase().as_str());
            out.entry(id).or_insert(there.then_some(name));
        }
    }
    out
}

fn built_name(preferred: &str, id: u64) -> String {
    match preferred.rfind('.') {
        Some(dot) if dot > 0 => format!("{}-{id}{}", &preferred[..dot], &preferred[dot..]),
        _ => format!("{preferred}-{id}"),
    }
}

/// A slide's drawing order (field 42, back to front), or its owned objects (field 7) when it has none.
fn z_order(m: Msg) -> Vec<u64> {
    let z: Vec<u64> = m.references(42).take(MAX_SLIDE_OBJECTS).collect();
    if z.is_empty() { m.references(7).take(MAX_SLIDE_OBJECTS).collect() } else { z }
}

fn placeholder(kind: Option<u32>) -> Placeholder {
    match kind {
        Some(1) => Placeholder::SlideNumber,
        Some(2) => Placeholder::Title,
        Some(3) => Placeholder::Body,
        Some(4) => Placeholder::Object,
        _ => Placeholder::Other,
    }
}

/// An object that is only marked by its box.
fn boxed(drawable: Option<Msg>, kind: ObjectKind) -> Option<Object> {
    let geo = geometry(drawable)?;
    Some(Object { rect: geo.rect, rotation: geo.rotation, flip_h: false, flip_v: false, from_master: false, kind })
}

/// `TSD.GeometryArchive` of a drawable: 1 position, 2 size, 3 flags (bit 0: width fixed, bit 1: height fixed;
/// clear means the box follows its words), 4 angle (degrees counter-clockwise).
struct Geo {
    rect: Rect,
    rotation: f32,
    width_fixed: bool,
    height_fixed: bool,
}

fn geometry(drawable: Option<Msg>) -> Option<Geo> {
    let g = drawable?.msg(1)?;
    let (p, s) = (g.msg(1), g.msg(2));
    let f = |m: Option<Msg>, n: u32| m.and_then(|m| m.f32(n)).unwrap_or(0.0);
    let rect = Rect { x: coord(f(p, 1)), y: coord(f(p, 2)), w: extent(f(s, 1)), h: extent(f(s, 2)) };
    let flags = g.u32(3).unwrap_or(3);
    Some(Geo { rect, rotation: clockwise(g.f32(4).unwrap_or(0.0)), width_fixed: flags & 1 != 0, height_fixed: flags & 2 != 0 })
}

fn coord(v: f32) -> f32 {
    if v.is_finite() { v.clamp(-MAX_COORD, MAX_COORD) } else { 0.0 }
}

fn extent(v: f32) -> f32 {
    if v.is_finite() { v.clamp(0.0, MAX_COORD) } else { 0.0 }
}

/// Keynote's counter-clockwise angle as degrees clockwise, 0 to 360.
fn clockwise(angle: f32) -> f32 {
    let r = (360.0 - angle).rem_euclid(360.0);
    if r.is_finite() && r < 360.0 { r } else { 0.0 }
}

/// What a shape's outline (`TSD.PathSourceArchive`) is, as far as it matters here.
#[derive(Debug, Clone, Copy, PartialEq)]
enum PathKind {
    Rect,
    Line(Point, Point),
    Other,
}

struct PathInfo {
    kind: PathKind,
    /// The size the path was drawn in.
    natural: Option<Size>,
    flip_h: bool,
    flip_v: bool,
}

impl PathInfo {
    /// A point of the path in slide points, for a box at `rect`.
    fn to_slide(&self, p: Point, rect: Rect) -> Point {
        let n = self.natural.unwrap_or(Size { w: rect.w, h: rect.h });
        let (sx, sy) = (if n.w > 0.0 { rect.w / n.w } else { 1.0 }, if n.h > 0.0 { rect.h / n.h } else { 1.0 });
        let x = if self.flip_h { n.w - p.x } else { p.x };
        let y = if self.flip_v { n.h - p.y } else { p.y };
        Point { x: coord(rect.x + x * sx), y: coord(rect.y + y * sy) }
    }
}

/// `TSD.PathSourceArchive`: 1/2 flips, 5 a bezier path (`2` its natural size, `3` the path). Rounded rectangles,
/// stars and arrows (fields 3 and 4) are other outlines. No path at all is the plain box.
fn path_of(ps: Option<Msg>) -> PathInfo {
    let mut info = PathInfo { kind: PathKind::Rect, natural: None, flip_h: false, flip_v: false };
    let Some(ps) = ps else { return info };
    info.flip_h = ps.bool(1).unwrap_or(false);
    info.flip_v = ps.bool(2).unwrap_or(false);
    if let Some(b) = ps.msg(5) {
        info.natural = b.msg(2).map(|s| Size { w: extent(s.f32(1).unwrap_or(0.0)), h: extent(s.f32(2).unwrap_or(0.0)) });
        info.kind = b.msg(3).map_or(PathKind::Other, classify);
    } else if ps.has(3) || ps.has(4) {
        info.kind = PathKind::Other;
    }
    info
}

/// `TSP.Path` (`1 elements {1 type, 2 points}`; types 1 move, 2 line, 3 quad curve, 4 curve, 5 close): a closed
/// path of four or five axis-aligned straight sides is a rectangle, a single move and line is a line, anything
/// else (a shape-library drawing) is another outline.
fn classify(path: Msg) -> PathKind {
    let mut els: Vec<(u32, Option<Point>)> = Vec::new();
    for e in path.msgs(1) {
        if els.len() >= MAX_PATH {
            return PathKind::Other;
        }
        let point = e.msg(2).map(|p| Point { x: coord(p.f32(1).unwrap_or(0.0)), y: coord(p.f32(2).unwrap_or(0.0)) });
        els.push((e.u32(1).unwrap_or(0), point));
    }
    // Keynote ends many paths with a stray move.
    while els.len() > 1 && els.last().is_some_and(|(t, _)| *t == 1) {
        els.pop();
    }
    let types: Vec<u32> = els.iter().map(|(t, _)| *t).collect();
    // The corners: the point of each move and line (a close may carry one too; it is not a corner).
    let corners: Vec<Option<Point>> = els.iter().filter(|(t, _)| *t == 1 || *t == 2).map(|(_, p)| *p).collect();
    let Some(points) = corners.into_iter().collect::<Option<Vec<Point>>>() else { return PathKind::Other };
    match types.as_slice() {
        [1, 2] => PathKind::Line(points[0], points[1]),
        [1, 2, 2, 2, 5] | [1, 2, 2, 2, 2, 5] if axis_aligned(&points) => PathKind::Rect,
        _ => PathKind::Other,
    }
}

/// Every side (the closing one too) runs straight across or straight down.
fn axis_aligned(points: &[Point]) -> bool {
    let span = points.iter().fold(0.0f32, |m, p| m.max(p.x.abs()).max(p.y.abs()));
    let tol = 0.01 * span + 0.01;
    (0..points.len()).all(|i| {
        let (a, b) = (points[i], points[(i + 1) % points.len()]);
        (a.x - b.x).abs() <= tol || (a.y - b.y).abs() <= tol
    })
}

#[cfg(test)]
#[path = "read_tests.rs"]
mod tests;
