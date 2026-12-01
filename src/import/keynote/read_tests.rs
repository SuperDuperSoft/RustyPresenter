//! Crafted `.key` files built here object by object, and (when `RP_KEYNOTE_SAMPLES` names a folder of real ones)
//! checks against real files. The real files are private and stay outside the repository; their tests compare
//! counts and sizes only, never words.
use super::super::iwa::write::{iwa, object};
use super::super::model::*;
use super::super::proto::write as pb;
use super::super::ReadError;
use super::*;
use std::io::{Cursor, Write};
use std::time::{Duration, Instant};

fn zip_of(entries: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut w = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, data) in entries {
        w.start_file(*name, opts).unwrap();
        w.write_all(data).unwrap();
    }
    w.finish().unwrap().into_inner()
}

/// A document as a list of `(id, type, payload)` objects.
#[derive(Default)]
struct Key {
    objects: Vec<(u64, u32, Vec<u8>)>,
    files: Vec<(&'static str, Vec<u8>)>,
}

const SHOW: u64 = 2;

impl Key {
    /// A document whose slide tree lists `roots`, 1920 x 1080.
    fn new(roots: &[u64]) -> Key {
        let mut k = Key::default();
        k.add(1, 1, pb::reference(2, SHOW));
        let tree: Vec<u8> = roots.iter().flat_map(|r| pb::reference(2, *r)).collect();
        let size = [pb::float(1, 1920.0), pb::float(2, 1080.0)].concat();
        k.add(SHOW, 2, [pb::bytes(3, &tree), pb::bytes(4, &size)].concat());
        k
    }

    fn add(&mut self, id: u64, kind: u32, payload: Vec<u8>) -> &mut Self {
        self.objects.push((id, kind, payload));
        self
    }

    /// A slide node `id` showing slide `id + 1000`, with `children`, `skipped` and the slide-number flag.
    fn node(&mut self, id: u64, children: &[u64], skipped: bool, number: bool) -> &mut Self {
        let mut p: Vec<u8> = children.iter().flat_map(|c| pb::reference(1, *c)).collect();
        p.extend(pb::reference(2, id + 1000));
        p.extend(pb::int(4, skipped as u64));
        p.extend(pb::int(18, number as u64));
        self.add(id, 4, p)
    }

    /// Slide `id` with `fields` (its drawing order, master and so on).
    fn slide(&mut self, id: u64, fields: Vec<u8>) -> &mut Self {
        self.add(id, 5, fields)
    }

    /// The objects one after another, as an `.iwa` holds them unpacked.
    fn stream(&self) -> Vec<u8> {
        self.objects.iter().flat_map(|(id, kind, p)| object(*id, *kind, p)).collect()
    }

    fn bytes(&self) -> Vec<u8> {
        self.with_iwa(iwa(&self.stream(), 1000))
    }

    /// The package with `Index/Document.iwa` holding `iwa` as it is.
    fn with_iwa(&self, iwa: Vec<u8>) -> Vec<u8> {
        let mut entries = vec![("Index/Document.iwa", iwa)];
        entries.extend(self.files.iter().cloned());
        zip_of(&entries)
    }

    fn read(&self) -> Show {
        read(Cursor::new(self.bytes())).unwrap().0
    }
}

fn z(ids: &[u64]) -> Vec<u8> {
    ids.iter().flat_map(|i| pb::reference(42, *i)).collect()
}

/// Field 1 (`super`) of a drawable object: a `TSD.DrawableArchive` with a geometry (position, size, flags 3 =
/// fixed, angle).
fn drawable(x: f32, y: f32, w: f32, h: f32, angle: f32) -> Vec<u8> {
    let geo = [
        pb::bytes(1, &[pb::float(1, x), pb::float(2, y)].concat()),
        pb::bytes(2, &[pb::float(1, w), pb::float(2, h)].concat()),
        pb::int(3, 3),
        pb::float(4, angle),
    ]
    .concat();
    pb::bytes(1, &pb::bytes(1, &geo))
}

/// A `TSP.Path` from `(type, x, y)` elements.
fn path(elements: &[(u64, f32, f32)]) -> Vec<u8> {
    let els: Vec<u8> = elements
        .iter()
        .flat_map(|(t, x, y)| pb::bytes(1, &[pb::int(1, *t), pb::bytes(2, &[pb::float(1, *x), pb::float(2, *y)].concat())].concat()))
        .collect();
    let bezier = [pb::bytes(2, &[pb::float(1, 100.0), pb::float(2, 50.0)].concat()), pb::bytes(3, &els)].concat();
    pb::bytes(5, &bezier)
}

const RECT: &[(u64, f32, f32)] = &[(1, 0.0, 0.0), (2, 100.0, 0.0), (2, 100.0, 50.0), (2, 0.0, 50.0), (5, 0.0, 0.0), (1, 0.0, 0.0)];

/// A `TSWP.ShapeInfoArchive` at (10, 20) 100 x 50 with text storage `storage` and style `style`.
fn text_box(storage: u64, style: Option<u64>) -> Vec<u8> {
    let mut shape = drawable(10.0, 20.0, 100.0, 50.0, 0.0);
    if let Some(s) = style {
        shape.extend(pb::reference(2, s));
    }
    shape.extend(pb::bytes(3, &path(RECT)));
    [pb::bytes(1, &shape), pb::reference(4, storage)].concat()
}

/// A storage with `text`, and `(position, object)` entries for the paragraph-style (5), character-style (8) and
/// attachment (9) tables.
fn storage(text: &str, tables: &[(u32, &[(u64, Option<u64>)])]) -> Vec<u8> {
    let mut p = pb::bytes(3, text.as_bytes());
    for (field, entries) in tables {
        let es: Vec<u8> = entries
            .iter()
            .flat_map(|(at, obj)| {
                let mut e = pb::int(1, *at);
                if let Some(o) = obj {
                    e.extend(pb::reference(2, *o));
                }
                pb::bytes(1, &e)
            })
            .collect();
        p.extend(pb::bytes(*field, &es));
    }
    p
}

fn rgb(r: f32, g: f32, b: f32) -> Vec<u8> {
    [pb::int(1, 1), pb::float(3, r), pb::float(4, g), pb::float(5, b), pb::float(6, 1.0)].concat()
}

/// A colour fill (`TSD.FillArchive.1`).
fn color_fill(r: f32, g: f32, b: f32) -> Vec<u8> {
    pb::bytes(1, &rgb(r, g, b))
}

/// A `TSWP.ShapeStyleArchive` with a fill and a parent.
fn box_style(fill: Option<Vec<u8>>, parent: Option<u64>) -> Vec<u8> {
    let tss = parent.map(|p| pb::reference(3, p)).unwrap_or_default();
    let mut tsd = pb::bytes(1, &tss);
    if let Some(f) = fill {
        tsd.extend(pb::bytes(11, &pb::bytes(1, &f)));
    }
    pb::bytes(1, &tsd)
}

fn texts(s: &Slide) -> Vec<String> {
    s.objects.iter().filter_map(|o| match &o.kind { ObjectKind::Shape(sh) => Some(sh.text()), _ => None }).collect()
}

#[test]
fn slides_come_in_show_order_skipped_ones_left_out() {
    // 10 (with child 11), 20 skipped, 30.
    let mut k = Key::new(&[10, 20, 30]);
    k.node(10, &[11], false, false).node(11, &[], false, false).node(20, &[], true, false).node(30, &[], false, false);
    for id in [1010, 1011, 1020, 1030] {
        k.slide(id, pb::bytes(10, format!("s{id}").as_bytes()));
    }
    let show = k.read();
    assert_eq!(show.size, Size { w: 1920.0, h: 1080.0 });
    assert_eq!(show.slides.len(), 3);
    assert_eq!(show.slides.iter().map(|s| s.number).collect::<Vec<_>>(), [1, 2, 3]);
    assert_eq!(show.skipped, 1);
    assert_eq!(show.left_out, 0);
}

#[test]
fn a_slide_tree_that_points_at_itself_ends() {
    let mut k = Key::new(&[10, 10, 11]);
    k.node(10, &[10, 11, 10], false, false).node(11, &[10], false, false).slide(1010, vec![]).slide(1011, vec![]);
    let show = k.read();
    assert_eq!(show.slides.len(), 2, "each node once");
}

#[test]
fn a_deep_slide_tree_stops_at_its_depth_limit() {
    let mut k = Key::new(&[100]);
    for id in 100..140 {
        k.node(id, &[id + 1], false, false).slide(id + 1000, vec![]);
    }
    assert_eq!(k.read().slides.len(), MAX_DEPTH);
}

#[test]
fn a_node_whose_slide_is_missing_or_is_another_type_is_left_out() {
    let mut k = Key::new(&[10, 11]);
    k.node(10, &[], false, false).node(11, &[], false, false).add(1011, 2001, vec![]);
    assert_eq!(k.read().slides.len(), 0);
}

#[test]
fn text_boxes_keep_their_runs_and_resolved_looks() {
    let mut k = Key::new(&[10]);
    k.node(10, &[], false, false).slide(1010, z(&[50]));
    k.add(50, 2011, text_box(60, None));
    // "Hello world" + paragraph "Second": a bold character style from 6 to 11; one paragraph style for both.
    k.add(60, 2001, storage("Hello world\nSecond", &[(5, &[(0, Some(70)), (12, None)]), (8, &[(6, Some(80)), (11, None)])]));
    let char_props = [pb::float(3, 48.0), pb::bytes(5, b"ArialMT"), pb::bytes(7, &rgb(1.0, 0.0, 0.0))].concat();
    k.add(70, 2022, [pb::bytes(11, &char_props), pb::bytes(12, &pb::int(1, 2))].concat());
    k.add(80, 2021, pb::bytes(11, &pb::int(1, 1)));
    let show = k.read();
    let s = &show.slides[0];
    assert_eq!(texts(s), ["Hello world\nSecond"]);
    let ObjectKind::Shape(sh) = &s.objects[0].kind else { panic!() };
    assert_eq!(s.objects[0].rect, Rect { x: 10.0, y: 20.0, w: 100.0, h: 50.0 });
    assert_eq!(sh.outline, Outline::Rect);
    assert_eq!(sh.paras.len(), 2);
    let p = &sh.paras[0];
    assert_eq!(p.align, Align::Center);
    assert_eq!(p.runs.iter().map(|r| r.text.as_str()).collect::<Vec<_>>(), ["Hello ", "world"]);
    assert!(!p.runs[0].style.bold && p.runs[1].style.bold);
    assert_eq!(p.runs[0].style.font.as_deref(), Some("ArialMT"));
    assert_eq!(p.runs[0].style.size, Some(48.0));
    assert_eq!(p.runs[0].style.color, Some(Color { r: 255, g: 0, b: 0, a: 255 }));
    assert_eq!(sh.paras[1].align, Align::Center, "an entry without a style keeps the one before");
    assert_eq!(sh.paras[1].runs[0].style.size, Some(48.0));
}

#[test]
fn text_positions_inside_a_character_or_past_the_end_do_not_break_it() {
    let mut k = Key::new(&[10]);
    k.node(10, &[], false, false).slide(1010, z(&[50]));
    k.add(50, 2011, text_box(60, None));
    // "a😀b": position 2 is inside the emoji; 99 is past the end.
    k.add(60, 2001, storage("a😀b", &[(8, &[(2, Some(80)), (99, Some(80))]), (5, &[(u32::MAX as u64, Some(1))])]));
    k.add(80, 2021, pb::bytes(11, &pb::int(1, 1)));
    let show = k.read();
    assert_eq!(texts(&show.slides[0]), ["a😀b"]);
    let ObjectKind::Shape(sh) = &show.slides[0].objects[0].kind else { panic!() };
    assert_eq!(sh.paras[0].runs.iter().map(|r| r.text.as_str()).collect::<Vec<_>>(), ["a😀", "b"]);
}

#[test]
fn line_breaks_tabs_and_capitals() {
    let mut k = Key::new(&[10]);
    k.node(10, &[], false, false).slide(1010, z(&[50]));
    k.add(50, 2011, text_box(60, None));
    k.add(60, 2001, storage("one\u{2028}two\tthree\u{1}", &[(5, &[(0, Some(70))])]));
    k.add(70, 2022, pb::bytes(11, &pb::int(13, 1)));
    let show = k.read();
    assert_eq!(texts(&show.slides[0]), ["ONE\nTWO\tTHREE"]);
}

#[test]
fn the_slide_number_shows_only_when_the_slide_says_so() {
    let mut k = Key::new(&[10, 11]);
    k.node(10, &[], false, true).node(11, &[], false, false);
    for id in [1010, 1011] {
        k.slide(id, [z(&[50]), pb::reference(20, 50)].concat());
    }
    k.add(50, 7, [pb::bytes(1, &text_box(60, None)), pb::int(2, 1)].concat());
    k.add(60, 2001, storage("\u{FFFC}", &[(9, &[(0, Some(90))])]));
    k.add(90, 2043, vec![]);
    let show = k.read();
    assert!(show.slides[0].number_shown);
    assert_eq!(texts(&show.slides[0]), ["1"]);
    let ObjectKind::Shape(sh) = &show.slides[0].objects[0].kind else { panic!() };
    assert_eq!(sh.placeholder, Some(Placeholder::SlideNumber));
    assert!(show.slides[1].objects.is_empty());
}

#[test]
fn empty_boxes_without_a_fill_are_left_out_and_other_fields_dropped() {
    let mut k = Key::new(&[10]);
    k.node(10, &[], false, false).slide(1010, z(&[50, 51]));
    k.add(50, 2011, text_box(60, None)).add(60, 2001, storage(" \u{FFFC}\n ", &[]));
    k.add(51, 2011, text_box(61, Some(70))).add(61, 2001, storage("", &[]));
    k.add(70, 2025, box_style(Some(color_fill(1.0, 1.0, 1.0)), None));
    let s = &k.read().slides[0];
    assert_eq!(s.objects.len(), 1, "only the filled one");
    let ObjectKind::Shape(sh) = &s.objects[0].kind else { panic!() };
    assert_eq!(sh.fill, Some(Fill::Color(Color { r: 255, g: 255, b: 255, a: 255 })));
}

#[test]
fn master_objects_come_first_without_placeholders_or_per_slide_copies() {
    let mut k = Key::new(&[10]);
    k.node(10, &[], false, false);
    // Master 900: a filled box (51), a placeholder (52) and a tagged object (53) every slide copies.
    let tag = pb::bytes(28, &[pb::bytes(1, b"tag"), pb::reference(2, 53)].concat());
    k.add(900, 5, [z(&[51, 52, 53]), tag, pb::bytes(10, b"Blank")].concat());
    k.slide(1010, [z(&[54]), pb::reference(17, 900)].concat());
    k.add(70, 2025, box_style(Some(color_fill(0.0, 0.0, 1.0)), None));
    k.add(51, 2011, text_box(61, Some(70))).add(61, 2001, storage("", &[]));
    k.add(52, 7, pb::bytes(1, &text_box(62, None))).add(62, 2001, storage("title", &[]));
    k.add(53, 2011, text_box(63, None)).add(63, 2001, storage("copied", &[]));
    k.add(54, 2011, text_box(64, None)).add(64, 2001, storage("own", &[]));
    let s = &k.read().slides[0];
    assert_eq!(s.master.as_deref(), Some("Blank"));
    assert_eq!(s.objects.len(), 2);
    assert!(s.objects[0].from_master && !s.objects[1].from_master);
    assert_eq!(texts(s), ["", "own"]);
}

#[test]
fn a_slide_that_is_its_own_master_draws_its_objects_once() {
    let mut k = Key::new(&[10]);
    k.node(10, &[], false, false).slide(1010, [z(&[54, 54]), pb::reference(17, 1010)].concat());
    k.add(54, 2011, text_box(64, None)).add(64, 2001, storage("own", &[]));
    let s = &k.read().slides[0];
    assert_eq!(s.master, None);
    assert_eq!(texts(s), ["own"]);
}

#[test]
fn text_boxes_keep_their_columns_and_gap_in_points() {
    let mut k = Key::new(&[10]);
    k.node(10, &[], false, false).slide(1010, z(&[50, 51, 52]));
    k.add(60, 2001, storage("Words", &[]));
    // Box 50's style (70) says two columns 5% apart and 5 points of padding; its parent (71) says three, which
    // loses. Box 51 has no style; box 52's style asks for an absurd count.
    k.add(50, 2011, text_box(60, Some(70)));
    let columns = |n: u64, gap: f32| pb::bytes(4, &pb::bytes(1, &[pb::int(1, n), pb::float(2, gap)].concat()));
    let pad = pb::bytes(6, &[pb::float(1, 5.0), pb::float(2, 5.0), pb::float(3, 5.0), pb::float(4, 5.0)].concat());
    k.add(70, 2025, [box_style(None, Some(71)), pb::bytes(11, &[columns(2, 0.05), pad].concat())].concat());
    k.add(71, 2025, [box_style(None, None), pb::bytes(11, &columns(3, 0.1))].concat());
    k.add(51, 2011, text_box(60, None));
    k.add(52, 2011, text_box(60, Some(72)));
    k.add(72, 2025, pb::bytes(11, &columns(u64::MAX, 5.0)));
    let show = k.read();
    let shapes: Vec<&Shape> = show.slides[0].objects.iter().filter_map(|o| match &o.kind { ObjectKind::Shape(s) => Some(s), _ => None }).collect();
    assert_eq!(shapes.len(), 3);
    assert_eq!(shapes[0].columns, 2);
    assert!((shapes[0].column_gap - 4.5).abs() < 1e-4, "5% of the 90 points inside the padding: {}", shapes[0].column_gap);
    assert_eq!((shapes[1].columns, shapes[1].column_gap), (1, 0.0));
    assert_eq!(shapes[2].columns, MAX_COLUMNS);
    assert!(shapes[2].column_gap * f32::from(MAX_COLUMNS - 1) <= 90.0 + 1e-3, "the gaps leave room: {}", shapes[2].column_gap);
}

#[test]
fn backgrounds_come_from_the_slide_style_chain_then_the_master() {
    let mut k = Key::new(&[10, 11]);
    k.node(10, &[], false, false).node(11, &[], false, false);
    // Slide 1010's style (40) has a parent (41) that has the fill; styles 42 and 43 are each other's parents.
    k.slide(1010, pb::reference(1, 40));
    k.add(40, 9, pb::bytes(1, &pb::reference(3, 41)));
    k.add(41, 9, pb::bytes(11, &pb::bytes(1, &color_fill(0.0, 1.0, 0.0))));
    k.slide(1011, [pb::reference(1, 42), pb::reference(17, 900)].concat());
    k.add(42, 9, pb::bytes(1, &pb::reference(3, 43)));
    k.add(43, 9, pb::bytes(1, &pb::reference(3, 42)));
    k.add(900, 5, pb::reference(1, 44));
    let tiled = [pb::reference(6, 5), pb::int(2, 2)].concat();
    k.add(44, 9, pb::bytes(11, &pb::bytes(1, &pb::bytes(3, &tiled))));
    k.add(11006, 11006, pb::bytes(4, &[pb::int(1, 5), pb::bytes(3, b"paper.bmp")].concat()));
    k.files.push(("Data/paper-5.bmp", vec![1, 2, 3]));
    let show = k.read();
    assert_eq!(show.slides[0].background, Some(Fill::Color(Color { r: 0, g: 255, b: 0, a: 255 })));
    assert_eq!(show.slides[1].background, Some(Fill::Picture(PictureFill { file: Some("paper-5.bmp".into()), fit: PictureFit::Tile })));
}

#[test]
fn pictures_have_their_file_and_crop() {
    let mut k = Key::new(&[10]);
    k.node(10, &[], false, false).slide(1010, z(&[50, 51, 52, 53]));
    let pic = |data: u64, mask: Option<u64>| {
        let mut p = drawable(-34.0, 10.0, 338.0, 200.0, 0.0);
        p.extend(pb::reference(11, data));
        if let Some(m) = mask {
            p.extend(pb::reference(5, m));
        }
        p
    };
    k.add(50, 3005, pic(7, Some(60))).add(60, 3006, drawable(52.0, 0.0, 234.0, 200.0, 0.0));
    k.add(51, 3005, pic(8, None)).add(52, 3005, pic(9, None)).add(53, 3005, pic(10, None));
    let infos: Vec<u8> = [(7, "photo.jpg"), (8, "../../evil.png"), (9, "gone.png"), (10, "")]
        .iter()
        .flat_map(|(id, name)| pb::bytes(4, &[pb::int(1, *id), pb::bytes(4, name.as_bytes())].concat()))
        .collect();
    k.add(11006, 11006, infos);
    k.files.push(("Data/photo.jpg", vec![0xff, 0xd8]));
    let s = &k.read().slides[0];
    let files: Vec<Option<&str>> = s.objects.iter().map(|o| match &o.kind { ObjectKind::Picture(p) => p.file.as_deref(), _ => panic!() }).collect();
    assert_eq!(files, [Some("photo.jpg"), None, None, None], "unsafe, missing and left-out files are not there");
    let ObjectKind::Picture(p) = &s.objects[0].kind else { panic!() };
    assert_eq!(p.crop, Some(Rect { x: 18.0, y: 10.0, w: 234.0, h: 200.0 }));
    assert_eq!(s.objects[0].rect, Rect { x: -34.0, y: 10.0, w: 338.0, h: 200.0 });
}

#[test]
fn media_reads_data_files_by_plain_name_only() {
    let mut k = Key::new(&[]);
    k.files.push(("Data/photo.jpg", vec![1, 2, 3]));
    k.files.push(("secret.txt", vec![9]));
    let (_, mut media) = read(Cursor::new(k.bytes())).unwrap();
    assert_eq!(media.bytes("photo.jpg"), Some(vec![1, 2, 3]));
    assert_eq!(media.bytes("../secret.txt"), None);
    assert_eq!(media.bytes("sub/x.jpg"), None);
    assert_eq!(media.bytes("C:x.jpg"), None);
    assert_eq!(media.bytes(""), None);
    assert_eq!(media.bytes_max("photo.jpg", 2), None, "over the size asked");
}

#[test]
fn rotation_turns_clockwise() {
    let mut k = Key::new(&[10]);
    k.node(10, &[], false, false).slide(1010, z(&[50, 51, 52]));
    for (id, angle) in [(50, 15.0f32), (51, 0.0), (52, f32::NAN)] {
        let mut p = drawable(0.0, 0.0, 10.0, 10.0, angle);
        p.extend(pb::reference(11, 1));
        k.add(id, 3005, p);
    }
    let r: Vec<f32> = k.read().slides[0].objects.iter().map(|o| o.rotation).collect();
    assert_eq!(r, [345.0, 0.0, 0.0]);
}

#[test]
fn library_shapes_are_not_drawable_and_two_point_paths_are_lines() {
    let mut k = Key::new(&[10]);
    k.node(10, &[], false, false).slide(1010, z(&[50, 51, 52]));
    k.add(70, 2025, box_style(Some(color_fill(0.0, 0.5, 0.0)), None));
    let shape = |p: Vec<u8>| {
        let s = [drawable(10.0, 20.0, 100.0, 50.0, 0.0), pb::reference(2, 70), pb::bytes(3, &p)].concat();
        [pb::bytes(1, &s), pb::reference(4, 60)].concat()
    };
    k.add(60, 2001, storage("", &[]));
    k.add(50, 2011, shape(path(&[(1, 0.0, 0.0), (4, 10.0, 10.0), (4, 30.0, 5.0), (4, 0.0, 0.0), (5, 0.0, 0.0)])));
    k.add(51, 2011, shape(path(&[(1, 0.0, 25.0), (2, 100.0, 25.0)])));
    // A slanted four-sided path is not a rectangle.
    k.add(52, 2011, shape(path(&[(1, 0.0, 0.0), (2, 100.0, 10.0), (2, 90.0, 50.0), (2, 0.0, 40.0), (5, 0.0, 0.0)])));
    let s = &k.read().slides[0];
    let ObjectKind::Shape(frog) = &s.objects[0].kind else { panic!() };
    assert_eq!(frog.outline, Outline::NotDrawable);
    assert!(frog.fill.is_some(), "the fill is kept so the caller knows what was lost");
    assert_eq!(s.objects[1].kind, ObjectKind::Line { from: Point { x: 10.0, y: 45.0 }, to: Point { x: 110.0, y: 45.0 } });
    let ObjectKind::Shape(slant) = &s.objects[2].kind else { panic!() };
    assert_eq!(slant.outline, Outline::NotDrawable);
}

#[test]
fn a_group_that_holds_itself_ends() {
    let mut k = Key::new(&[10]);
    k.node(10, &[], false, false).slide(1010, z(&[50]));
    let group = |kids: &[u64]| [drawable(0.0, 0.0, 10.0, 10.0, 0.0), kids.iter().flat_map(|c| pb::reference(2, *c)).collect()].concat();
    k.add(50, 3008, group(&[50, 51]));
    k.add(51, 3008, group(&[50, 51, 52]));
    k.add(52, 3006, drawable(0.0, 0.0, 1.0, 1.0, 0.0));
    let s = &k.read().slides[0];
    let ObjectKind::Group(kids) = &s.objects[0].kind else { panic!() };
    let ObjectKind::Group(inner) = &kids[0].kind else { panic!() };
    assert_eq!(inner.len(), 1, "only the object not drawn yet");
}

#[test]
fn tables_charts_and_movies_are_marked_by_their_box() {
    let mut k = Key::new(&[10]);
    k.node(10, &[], false, false).slide(1010, z(&[50, 51, 52, 53]));
    for (id, kind) in [(50, 6000), (51, 5000), (52, 3007), (53, 9999)] {
        k.add(id, kind, drawable(1.0, 2.0, 3.0, 4.0, 0.0));
    }
    let kinds: Vec<ObjectKind> = k.read().slides[0].objects.iter().map(|o| o.kind.clone()).collect();
    assert_eq!(kinds, [ObjectKind::Table, ObjectKind::Chart, ObjectKind::Movie, ObjectKind::Other(9999)]);
}

#[test]
fn notes_come_with_their_slide() {
    let mut k = Key::new(&[10]);
    k.node(10, &[], false, false).slide(1010, pb::reference(27, 40));
    k.add(40, 15, pb::reference(1, 41)).add(41, 2001, storage("first\nsecond\n", &[]));
    assert_eq!(k.read().slides[0].notes, "first\nsecond");
}

#[test]
fn style_chains_that_loop_end() {
    let mut k = Key::new(&[10]);
    k.node(10, &[], false, false).slide(1010, z(&[50]));
    k.add(50, 2011, text_box(60, Some(71)));
    k.add(71, 2025, box_style(None, Some(72))).add(72, 2025, box_style(None, Some(71)));
    k.add(60, 2001, storage("x", &[(5, &[(0, Some(73))])]));
    k.add(73, 2022, pb::bytes(1, &pb::reference(3, 73)));
    assert_eq!(texts(&k.read().slides[0]), ["x"]);
}

#[test]
fn numbers_out_of_range_are_clamped() {
    let mut k = Key::new(&[10]);
    k.node(10, &[], false, false).slide(1010, z(&[50]));
    let mut p = drawable(1e30, f32::NEG_INFINITY, -5.0, 1e30, 1e30);
    p.extend(pb::reference(11, 1));
    k.add(50, 3005, p);
    let o = &k.read().slides[0].objects[0];
    assert_eq!(o.rect, Rect { x: MAX_COORD, y: 0.0, w: 0.0, h: MAX_COORD });
    assert!((0.0..360.0).contains(&o.rotation));
}

#[test]
fn files_that_are_not_keynote_say_why() {
    let err = |bytes: Vec<u8>| read(Cursor::new(bytes)).err().unwrap();
    assert_eq!(err(b"not a zip".to_vec()), ReadError::NotKeynote);
    assert_eq!(err(zip_of(&[("word/document.xml", vec![])])), ReadError::NotKeynote);
    assert_eq!(err(zip_of(&[("Index.zip", vec![]), ("Metadata/Properties.plist", vec![])])), ReadError::TooOld);
    assert_eq!(err(zip_of(&[("Index/Document.iwa", vec![]), (".iwph", vec![])])), ReadError::Password);
    // Objects but no document object.
    assert_eq!(err(zip_of(&[("Index/Document.iwa", iwa(&object(5, 4, b""), 100))])), ReadError::NotKeynote);
    assert!(!ReadError::TooOld.message().is_empty());
}

#[test]
fn a_chunk_claiming_a_huge_size_is_not_unpacked() {
    // One chunk whose Snappy header claims 4 GiB: nothing is allocated, nothing is read.
    let block = [pb::varint(u64::from(u32::MAX)), vec![0]].concat();
    let mut file = vec![0, block.len() as u8, 0, 0];
    file.extend(block);
    let bytes = zip_of(&[("Index/Document.iwa", file)]);
    assert_eq!(read(Cursor::new(bytes)).err(), Some(ReadError::NotKeynote));
}

#[test]
fn data_names_are_built_when_keynote_did_not_store_one() {
    assert_eq!(built_name("photo.jpg", 7), "photo-7.jpg");
    assert_eq!(built_name("mail 2.jpeg", 2681), "mail 2-2681.jpeg");
    assert_eq!(built_name("noext", 3), "noext-3");
    assert!(name_ok("mail 2-2681.jpeg"));
    for bad in ["", "a/b.png", "a\\b.png", "..", "x..y", "C:evil", "nul\0.png", "tab\t.png"] {
        assert!(!name_ok(bad), "{bad:?}");
    }
}

/// The real files, when `RP_KEYNOTE_SAMPLES` names their folder: `(file, slides, width, height)` and per-file
/// counts the prototype reader gave.
#[test]
fn real_keynote_files_read() {
    let Some(dir) = std::env::var_os("RP_KEYNOTE_SAMPLES") else { return };
    let dir = std::path::PathBuf::from(dir);
    struct Want {
        file: &'static str,
        slides: usize,
        size: (f32, f32),
        pictures: usize,
        tables: usize,
        bg: [usize; 3],
        master: usize,
        numbers: usize,
        crops: usize,
    }
    let wants = [
        Want { file: "sample-a.key", slides: 2, size: (1920.0, 1080.0), pictures: 1, tables: 0, bg: [2, 0, 0], master: 0, numbers: 0, crops: 0 },
        Want { file: "sample-b.key", slides: 13, size: (960.0, 540.0), pictures: 0, tables: 0, bg: [6, 3, 4], master: 0, numbers: 0, crops: 0 },
        Want { file: "sample-c.key", slides: 2, size: (1920.0, 1080.0), pictures: 0, tables: 1, bg: [2, 0, 0], master: 0, numbers: 0, crops: 0 },
        Want { file: "sample-d.key", slides: 11, size: (960.0, 540.0), pictures: 18, tables: 0, bg: [11, 0, 0], master: 0, numbers: 0, crops: 0 },
        Want { file: "sample-e.key", slides: 127, size: (720.0, 405.0), pictures: 2, tables: 0, bg: [127, 0, 0], master: 15, numbers: 117, crops: 0 },
        Want { file: "sample-f.key", slides: 116, size: (720.0, 405.0), pictures: 2, tables: 0, bg: [116, 0, 0], master: 13, numbers: 0, crops: 2 },
    ];
    for w in wants {
        let path = dir.join(w.file);
        let (show, mut media) = read_path(&path).unwrap_or_else(|e| panic!("{}: {e:?}", w.file));
        let all: Vec<&Object> = show.slides.iter().flat_map(|s| &s.objects).collect();
        let count = |f: &dyn Fn(&Object) -> bool| all.iter().filter(|o| f(o)).count();
        let pictures: Vec<&Picture> = all.iter().filter_map(|o| match &o.kind { ObjectKind::Picture(p) => Some(p), _ => None }).collect();
        let bg = |f: &dyn Fn(&Fill) -> bool| show.slides.iter().filter(|s| s.background.as_ref().is_some_and(f)).count();
        let bgs = [bg(&|f| matches!(f, Fill::Color(_))), bg(&|f| matches!(f, Fill::Gradient(_))), bg(&|f| matches!(f, Fill::Picture(_)))];
        let numbers = show.slides.iter().filter(|s| s.number_shown && s.objects.iter().any(is_number_box)).count();
        let lines = count(&|o| matches!(o.kind, ObjectKind::Line { .. }));
        let not_drawable = count(&|o| matches!(&o.kind, ObjectKind::Shape(s) if s.outline == Outline::NotDrawable));
        eprintln!("{}: {} slides, {} objects, {lines} lines, {not_drawable} not drawable", w.file, show.slides.len(), all.len());
        assert_eq!(show.slides.len(), w.slides, "{}", w.file);
        assert_eq!((show.size.w, show.size.h), w.size, "{}", w.file);
        assert_eq!(show.skipped + show.left_out, 0, "{}", w.file);
        assert_eq!(pictures.len(), w.pictures, "{}", w.file);
        assert_eq!(pictures.iter().filter(|p| p.crop.is_some()).count(), w.crops, "{}", w.file);
        assert_eq!(count(&|o| o.kind == ObjectKind::Table), w.tables, "{}", w.file);
        assert_eq!(bgs, w.bg, "{}", w.file);
        assert_eq!(count(&|o| o.from_master), w.master, "{}", w.file);
        assert_eq!(numbers, w.numbers, "{}", w.file);
        // Every picture's file is in the package and reads.
        for p in &pictures {
            let name = p.file.as_deref().unwrap_or_else(|| panic!("{}: a picture without its file", w.file));
            assert!(media.bytes(name).is_some_and(|b| !b.is_empty()), "{}", w.file);
        }
        // Every piece of words resolved a font, a size and a colour.
        for s in show.slides.iter().flat_map(|s| &s.objects) {
            if let ObjectKind::Shape(sh) = &s.kind {
                for r in sh.paras.iter().flat_map(|p| &p.runs).filter(|r| !r.text.trim().is_empty()) {
                    assert!(r.style.font.is_some() && r.style.size.is_some() && r.style.color.is_some(), "{}", w.file);
                }
            }
        }
    }
    // sample-b's four non-rectangle shapes are not drawable, so they never become green boxes.
    let (show, _) = read_path(&dir.join("sample-b.key")).unwrap();
    let frogs = show.slides[10].objects.iter().filter(|o| matches!(&o.kind, ObjectKind::Shape(s) if s.outline == Outline::NotDrawable)).count();
    assert_eq!(frogs, 4);
    // Slide 10's words run in two columns 5% of the box apart (Keynote draws the columns' middles about 263 and
    // 693 points across, as a share of 0.05 puts them), on a radial background whose first stop is in the
    // bottom-right corner and whose last is reached half the diagonal away (blue at the top-left).
    let two_columns = |s: &Slide| -> Vec<(u8, f32)> {
        s.objects.iter().filter_map(|o| match &o.kind { ObjectKind::Shape(sh) if sh.columns > 1 => Some((sh.columns, sh.column_gap)), _ => None }).collect()
    };
    let columns = two_columns(&show.slides[9]);
    assert_eq!(columns.len(), 1);
    assert_eq!(columns[0].0, 2);
    assert!((columns[0].1 - 0.05 * (828.0 - 7.2)).abs() < 0.05, "{columns:?}");
    let Some(Fill::Gradient(g)) = &show.slides[9].background else { panic!("{:?}", show.slides[9].background) };
    assert!(g.radial);
    assert_eq!((g.centre, g.radius), (Some((1.0, 1.0)), Some(0.5)));
    let (show, _) = read_path(&dir.join("sample-e.key")).unwrap();
    let columns = two_columns(&show.slides[9]);
    assert_eq!(columns.len(), 1);
    assert_eq!(columns[0].0, 2);
    assert!((columns[0].1 - 0.05 * (670.91 - 2.0 * 7.19874)).abs() < 0.05, "{columns:?}");
    // Thirteen boxes in the samples have two columns (as the prototype reader found), all 5% apart.
    let mut boxes = 0;
    for file in ["sample-a.key", "sample-b.key", "sample-c.key", "sample-d.key", "sample-e.key", "sample-f.key"] {
        let (show, _) = read_path(&dir.join(file)).unwrap();
        boxes += show.slides.iter().map(|s| two_columns(s).len()).sum::<usize>();
    }
    assert_eq!(boxes, 13);
}

fn is_number_box(o: &Object) -> bool {
    matches!(&o.kind, ObjectKind::Shape(s) if s.placeholder == Some(Placeholder::SlideNumber) && !s.text().is_empty())
}

/// A small document that uses most of what the reader reads: a master with a background and a filled box, text with
/// an emoji at a style cut, a paragraph style chain, a numbered list, a slide-number field, a group holding a picture
/// and a box, a table, a picture file and notes.
fn sample() -> Key {
    let mut k = Key::new(&[10, 11]);
    k.node(10, &[], false, true).node(11, &[], false, false);
    k.add(900, 5, [z(&[51]), pb::bytes(10, b"Blank"), pb::reference(1, 40)].concat());
    k.slide(1010, [z(&[50, 52]), pb::reference(17, 900), pb::reference(27, 45)].concat());
    k.slide(1011, [z(&[50, 53]), pb::reference(17, 900)].concat());
    k.add(40, 9, pb::bytes(11, &pb::bytes(1, &color_fill(0.0, 1.0, 0.0))));
    k.add(50, 2011, text_box(60, Some(70)));
    // "a😀b" then "second line" and a slide-number field at 16; a character style cut inside the emoji (2).
    let tables: &[(u32, &[(u64, Option<u64>)])] =
        &[(5, &[(0, Some(72))]), (7, &[(0, Some(90))]), (8, &[(2, Some(80)), (5, Some(81))]), (9, &[(16, Some(91))])];
    k.add(60, 2001, storage("a😀b\nsecond line\u{FFFC}", tables));
    k.add(70, 2025, box_style(Some(color_fill(0.0, 0.0, 1.0)), Some(71))).add(71, 2025, box_style(None, None));
    k.add(72, 2022, [pb::bytes(1, &pb::reference(3, 73)), pb::bytes(12, &pb::int(1, 2))].concat());
    k.add(73, 2022, pb::bytes(11, &pb::bytes(5, b"ArialMT")));
    k.add(80, 2021, pb::bytes(11, &pb::int(1, 1))).add(81, 2021, pb::bytes(11, &pb::int(2, 1)));
    k.add(90, 2023, [pb::bytes(11, &pb::varint(3)), pb::bytes(15, &pb::varint(4))].concat());
    k.add(91, 2043, vec![]);
    k.add(51, 2011, text_box(61, Some(70))).add(61, 2001, storage("", &[]));
    let group = [drawable(0.0, 0.0, 400.0, 300.0, 0.0), pb::reference(2, 54), pb::reference(2, 55)].concat();
    k.add(52, 3008, group);
    k.add(54, 3005, [drawable(0.0, 0.0, 200.0, 100.0, 15.0), pb::reference(11, 7)].concat());
    k.add(55, 2011, text_box(62, None)).add(62, 2001, storage("in a group", &[]));
    k.add(53, 6000, drawable(1.0, 2.0, 3.0, 4.0, 0.0));
    k.add(45, 15, pb::reference(1, 46)).add(46, 2001, storage("notes", &[]));
    k.add(11006, 11006, pb::bytes(4, &[pb::int(1, 7), pb::bytes(4, b"photo.jpg")].concat()));
    k.files.push(("Data/photo.jpg", vec![0xff, 0xd8]));
    k
}

#[test]
fn the_sample_reads_whole() {
    let show = sample().read();
    assert_eq!(show.slides.len(), 2);
    let s = &show.slides[0];
    assert_eq!(s.notes, "notes");
    assert_eq!(s.background, Some(Fill::Color(Color { r: 0, g: 255, b: 0, a: 255 })));
    assert_eq!(texts(s), ["", "a😀b\nsecond line1"]);
    // The box shared by both slides is read once, but its slide-number field still shows each slide's number.
    assert_eq!(texts(&show.slides[1]), ["", "a😀b\nsecond line2"]);
    let ObjectKind::Shape(sh) = &s.objects[1].kind else { panic!() };
    assert_eq!(sh.paras[0].runs.iter().map(|r| r.text.as_str()).collect::<Vec<_>>(), ["a😀", "b"]);
    assert!(!sh.paras[0].runs[0].style.bold && sh.paras[0].runs[1].style.bold);
    assert_eq!(sh.paras[0].runs[0].style.font.as_deref(), Some("ArialMT"), "through the paragraph style's parent");
    assert_eq!(sh.paras.iter().map(|p| p.bullet.as_deref()).collect::<Vec<_>>(), [Some("(I)"), Some("(II)")]);
    let ObjectKind::Group(kids) = &s.objects[2].kind else { panic!() };
    assert_eq!(kids.len(), 2);
    assert_eq!(show.slides[1].objects[2].kind, ObjectKind::Table);
}

/// Reads a package and fails when it takes longer than any real file could.
fn read_in_time(bytes: Vec<u8>) {
    let t = Instant::now();
    let _ = read(Cursor::new(bytes));
    assert!(t.elapsed() < Duration::from_secs(2), "took {:?}", t.elapsed());
}

/// A deterministic sweep over the sample: one byte changed at a time in the objects before they are packed, then in
/// the packed `.iwa` (chunk headers, Snappy lengths and tags), then the `.iwa` cut short. Every read must end, in
/// time, without a panic (any panic fails the test).
#[test]
fn corrupting_any_byte_never_panics_or_hangs() {
    let k = sample();
    let stream = k.stream();
    let step = (stream.len() / 400).max(1);
    for pos in (0..stream.len()).step_by(step) {
        for v in [0x00, 0xFF, 0x80, 0x7F, stream[pos] ^ 0x01] {
            let mut s = stream.clone();
            s[pos] = v;
            read_in_time(k.with_iwa(iwa(&s, 1000)));
        }
    }
    // Small chunks, so there are many headers and blocks to break.
    let packed = iwa(&stream, 64);
    let step = (packed.len() / 400).max(1);
    for pos in (0..packed.len()).step_by(step) {
        for v in [0x00, 0xFF, 0x80, 0x7F, packed[pos] ^ 0x01] {
            let mut p = packed.clone();
            p[pos] = v;
            read_in_time(k.with_iwa(p));
        }
        read_in_time(k.with_iwa(packed[..pos].to_vec()));
    }
}

/// Everything pointed at one big text box: a thousand nodes naming one slide, hundreds of slides each listing the
/// same thousand boxes, half of them sharing one storage of a thousand paragraphs and a big style table, half one
/// that holds only spaces (which shows nothing, so it is never kept). The read must end fast, read the repeated
/// slide once, and keep no more than the work limit allows.
#[test]
fn shared_text_shown_thousands_of_times_stays_bounded() {
    const SLIDES: u64 = 400;
    let shown: Vec<u64> = (10..10 + SLIDES).collect();
    let repeats: Vec<u64> = (5000..6000).collect();
    let mut k = Key::new(&[shown.clone(), repeats.clone()].concat());
    let boxes: Vec<u64> = (2000..3000).collect();
    for id in &shown {
        k.node(*id, &[], false, false).slide(id + 1000, z(&boxes));
    }
    for id in &repeats {
        k.add(*id, 4, pb::reference(2, 1010));
    }
    for id in &boxes {
        k.add(*id, 2011, text_box(if id % 2 == 0 { 7060 } else { 7061 }, None));
    }
    let text = "line\n".repeat(999) + &"y".repeat(50_000);
    // Storage and style ids stay clear of the slide nodes (10 to 409).
    let cuts: Vec<(u64, Option<u64>)> = (0..20_000u64).map(|i| (i * 3, Some(7080 + i % 2))).collect();
    k.add(7060, 2001, storage(&text, &[(8, &cuts[..])]));
    k.add(7061, 2001, storage(&" \n".repeat(999), &[]));
    k.add(7080, 2021, pb::bytes(11, &pb::int(1, 1))).add(7081, 2021, pb::bytes(11, &pb::int(1, 0)));
    let bytes = k.bytes();
    let t = Instant::now();
    let show = read(Cursor::new(bytes)).unwrap().0;
    assert!(t.elapsed() < Duration::from_secs(2), "took {:?}", t.elapsed());
    assert_eq!(show.slides.len() + show.left_out, SLIDES as usize, "the slide a thousand nodes name is read once");
    assert!(show.left_out > 0, "the work limit was reached");
    let runs: Vec<&Run> = show.slides.iter().flat_map(|s| &s.objects).flat_map(|o| match &o.kind {
        ObjectKind::Shape(sh) => sh.paras.iter().flat_map(|p| &p.runs).collect::<Vec<&Run>>(),
        _ => Vec::new(),
    }).collect();
    assert!(runs.len() as u64 <= MAX_WORK / 64, "{} runs", runs.len());
    assert!(runs.iter().map(|r| r.text.len() as u64).sum::<u64>() <= MAX_WORK);
}

/// One box of a thousand list paragraphs with a 100,000-entry character style table, every paragraph using a list
/// style with megabytes of unknown fields in front: the table is not scanned per paragraph and the list style is
/// read once.
#[test]
fn big_style_tables_and_list_styles_are_read_once() {
    let mut k = Key::new(&[10]);
    k.node(10, &[], false, false).slide(1010, z(&[50]));
    k.add(50, 2011, text_box(60, None));
    let text = "abcdefghij\n".repeat(999) + "abcdefghij";
    let len = text.len() as u64;
    let cuts: Vec<(u64, Option<u64>)> = (0..100_000u64).map(|i| (i * 7 % len, Some(80 + i % 2))).collect();
    k.add(60, 2001, storage(&text, &[(7, &[(0, Some(90))]), (8, &cuts[..])]));
    k.add(7080, 2021, pb::bytes(11, &pb::int(1, 1))).add(7081, 2021, pb::bytes(11, &pb::int(1, 0)));
    let junk: Vec<u8> = [0x08u8, 0x00].repeat(1 << 20);
    k.add(90, 2023, [junk, pb::bytes(11, &pb::varint(3)), pb::bytes(15, &pb::varint(0))].concat());
    let bytes = k.bytes();
    let t = Instant::now();
    let show = read(Cursor::new(bytes)).unwrap().0;
    assert!(t.elapsed() < Duration::from_secs(2), "took {:?}", t.elapsed());
    let ObjectKind::Shape(sh) = &show.slides[0].objects[0].kind else { panic!() };
    assert_eq!(sh.paras.len(), 1000);
    assert_eq!(sh.paras[0].bullet.as_deref(), Some("1."));
    assert_eq!(sh.paras[999].bullet.as_deref(), Some("1000."));
    assert_eq!(sh.text(), text, "runs split by the table keep every character");
}
