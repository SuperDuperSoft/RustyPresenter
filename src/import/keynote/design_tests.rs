//! Keynote shows built by hand as `model::Show` values and converted, and (when `RP_KEYNOTE_SAMPLES` names a folder
//! of real files) every real file converted. The real files are private; their test checks counts only, never words.
use super::super::model::*;
use super::*;
use crate::design::{Design, Fit, ObjKind, Shape as DShape};
use std::io::Cursor;

fn png(w: u32, h: u32) -> Vec<u8> {
    let img = image::RgbaImage::from_fn(w, h, |x, _| if x < w / 2 { image::Rgba([255, 0, 0, 255]) } else { image::Rgba([0, 0, 255, 255]) });
    let mut out = Vec::new();
    img.write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png).unwrap();
    out
}

/// Converts `show` with `files` as its `Data/` folder and only the fonts `fonts` installed; keeps what was stored
/// as (asset, bytes).
fn run(show: &Show, files: &[(&str, Vec<u8>)], fonts: &[&str]) -> (Converted, Vec<(AssetId, Vec<u8>)>) {
    let mut stored = Vec::new();
    let mut put = |b: &[u8], ext: &str| {
        let id = format!("asset{}.{ext}", stored.len());
        stored.push((id.clone(), b.to_vec()));
        Some(id)
    };
    let mut read = |name: &str| files.iter().find(|(n, _)| *n == name).map(|(_, b)| b.clone());
    let has = |f: &str, _: bool, _: bool| fonts.iter().any(|n| n.eq_ignore_ascii_case(f));
    let c = convert_with(show, &mut read, &mut put, &Typeset { has: &has, width: &half_wide }, &|| false);
    (c, stored)
}

/// Words measured as half their size a character, whatever the font.
fn half_wide(_: &str, px: f32, _: bool, _: bool, text: &str) -> Option<f32> {
    Some(text.chars().count() as f32 * px * 0.5)
}

fn no_face(_: &str, _: bool, _: bool) -> bool {
    false
}

fn no_width(_: &str, _: f32, _: bool, _: bool, _: &str) -> Option<f32> {
    None
}

/// A computer without fonts, whose words cannot be measured.
const NO_FONTS: Typeset<'static> = Typeset { has: &no_face, width: &no_width };

fn show(slides: Vec<Slide>) -> Show {
    Show { size: Size { w: 1920.0, h: 1080.0 }, slides, skipped: 0, left_out: 0 }
}

fn slide(objects: Vec<Object>) -> Slide {
    Slide { number: 1, objects, ..Slide::default() }
}

fn obj(kind: ObjectKind) -> Object {
    Object { rect: Rect { x: 192.0, y: 108.0, w: 960.0, h: 540.0 }, rotation: 0.0, flip_h: false, flip_v: false, from_master: false, kind }
}

fn black() -> Color {
    Color { r: 0, g: 0, b: 0, a: 255 }
}

fn run_of(text: &str, font: &str) -> model::Run {
    model::Run { text: text.into(), style: CharStyle { font: Some(font.into()), size: Some(40.0), color: Some(black()), ..CharStyle::default() } }
}

fn words(paras: Vec<model::Para>) -> Object {
    obj(ObjectKind::Shape(model::Shape { paras, ..model::Shape::default() }))
}

fn para(runs: Vec<model::Run>) -> model::Para {
    model::Para { runs, ..model::Para::default() }
}

fn filled(outline: KOutline) -> Object {
    obj(ObjectKind::Shape(model::Shape { outline, fill: Some(Fill::Color(Color { r: 0, g: 200, b: 0, a: 255 })), ..model::Shape::default() }))
}

/// The text boxes of a slide: (text, object).
fn texts(d: &Design) -> Vec<(&str, &Obj)> {
    d.objects.iter().filter_map(|o| match &o.kind { ObjKind::Text { text, .. } => Some((text.as_str(), o)), _ => None }).collect()
}

fn is_grey(o: &Obj) -> bool {
    o.look.fill.as_deref() == Some("#4b5563")
}

#[test]
fn turns_stay_clockwise_as_the_reader_gave_them() {
    // The reader has already turned Keynote's counter-clockwise angle into degrees clockwise.
    let mut a = filled(KOutline::Rect);
    a.rotation = 30.0;
    let mut b = filled(KOutline::Rect);
    b.rotation = 300.0;
    let (c, _) = run(&show(vec![slide(vec![a, b])]), &[], &[]);
    let turns: Vec<f32> = c.slides[0].objects[1..].iter().map(|o| o.rotation).collect();
    // 300 clockwise is the same turn as 60 the other way; sanitise keeps turns within ±180.
    assert_eq!(turns, [30.0, -60.0]);
}

#[test]
fn postscript_names_become_families_with_their_faces() {
    let f = |ps: &str| {
        let x = face(ps, false, false, &no_face);
        (x.family, x.bold, x.italic)
    };
    assert_eq!(f("ArialMT"), ("Arial".into(), false, false));
    assert_eq!(f("Arial-BoldMT"), ("Arial".into(), true, false));
    assert_eq!(f("Arial-ItalicMT"), ("Arial".into(), false, true));
    assert_eq!(f("ArialRoundedMTBold"), ("Arial Rounded MT Bold".into(), false, false));
    assert_eq!(f("BradleyHandITCTT-Bold"), ("Bradley Hand".into(), true, false));
    assert_eq!(f("Calibri-Light"), ("Calibri Light".into(), false, false));
    assert_eq!(f("HelveticaNeue-Medium"), ("Helvetica Neue".into(), false, false));
    assert_eq!(f("Helvetica-BoldOblique"), ("Helvetica".into(), true, true));
    assert_eq!(f("AmericanTypewriter-Semibold"), ("American Typewriter".into(), true, false));
    assert_eq!(f("Georgia-BoldItalic"), ("Georgia".into(), true, true));
    assert_eq!(f("OpenSans-Light"), ("Open Sans".into(), false, false));
    assert_eq!(f("SegoeUI"), ("Segoe UI".into(), false, false));
    assert_eq!(f(".SFNS-Regular"), (String::new(), false, false));
}

#[test]
fn a_mac_font_this_computer_lacks_becomes_one_it_has() {
    let windows = |n: &str, _: bool, _: bool| ["Arial", "Segoe Print", "Comic Sans MS", "Calibri"].contains(&n);
    let fam = |ps: &str, has: &dyn Fn(&str, bool, bool) -> bool| face(ps, false, false, has).family;
    assert_eq!(fam("Helvetica-Bold", &windows), "Arial");
    assert_eq!(fam("HelveticaNeue", &windows), "Arial");
    assert_eq!(fam("Chalkduster", &windows), "Segoe Print");
    assert_eq!(fam("Noteworthy-Bold", &windows), "Segoe Print");
    assert_eq!(fam("MarkerFelt-Thin", &windows), "Segoe Print");
    assert_eq!(fam("Calibri-Light", &windows), "Calibri");
    // Installed: kept as it is.
    let mac = |n: &str, _: bool, _: bool| ["Helvetica", "Chalkduster"].contains(&n);
    assert_eq!(fam("Helvetica", &mac), "Helvetica");
    assert_eq!(fam("Chalkduster", &mac), "Chalkduster");
    // No stand-in installed either: the name stays, so the missing font is reported as usual.
    assert_eq!(fam("Herculanum", &no_face), "Herculanum");
    // A bold face keeps its boldness through the stand-in.
    assert!(face("Noteworthy-Bold", false, false, &windows).bold);
}

#[test]
fn a_family_counts_only_with_the_face_the_words_need() {
    // Helvetica's only face here is another design's bold (a rounded one that also calls itself Helvetica is not
    // counted at all by `Fonts::installed_face`; this is a real Helvetica Bold alone).
    let pc = |n: &str, bold: bool, italic: bool| match n {
        "Helvetica" => bold && !italic,
        "Arial" => true,
        "Papyrus" => !bold && !italic,
        "Georgia" => true,
        _ => false,
    };
    let f = |ps: &str, bold: bool| {
        let x = face(ps, bold, false, &pc);
        (x.family, x.bold, x.italic)
    };
    // Plain Helvetica words: Helvetica has no plain face, so Arial; bold ones keep Helvetica.
    assert_eq!(f("Helvetica", false), ("Arial".into(), false, false));
    assert_eq!(f("Helvetica-Bold", false), ("Helvetica".into(), true, false));
    assert_eq!(f("Helvetica", true), ("Helvetica".into(), true, false));
    // Bold Herculanum words: its stand-in Papyrus has no bold, so they are plain Papyrus rather than bold Georgia.
    assert_eq!(f("Herculanum", true), ("Papyrus".into(), false, false));
    assert_eq!(f("Herculanum", false), ("Papyrus".into(), false, false));
    // Bold from the words' style (not the name) counts too, through the box's runs.
    let mut bold = run_of("Hallelujah", "Herculanum");
    bold.style.bold = true;
    let mut read = |_: &str| None;
    let mut put = |_: &[u8], _: &str| None;
    let c = convert_with(&show(vec![slide(vec![words(vec![para(vec![bold])])])]), &mut read, &mut put, &Typeset { has: &pc, width: &half_wide }, &|| false);
    let ObjKind::Text { style, .. } = &texts(&c.slides[0])[0].1.kind else { panic!() };
    assert_eq!((style.font.as_str(), style.bold), ("Papyrus", false));
}

/// A text box that grows with its words, `w` points wide (the slide is 1920 points, one point a pixel).
fn growing(text: &str, w: f32, align: Align, rotation: f32) -> Object {
    let mut p = para(vec![run_of(text, "ArialMT")]);
    p.align = align;
    let mut o = obj(ObjectKind::Shape(model::Shape { paras: vec![p], grows: true, ..model::Shape::default() }));
    o.rect.w = w;
    o.rotation = rotation;
    o
}

#[test]
fn a_growing_box_widens_to_keep_a_word_whole_where_its_alignment_holds_it() {
    // "Welcomed!" is 9 characters at 40 px: 180 px, and the renderer's 16 px each side.
    let want = 180.0 + 32.0 + 1.0;
    let objects = vec![
        growing("Welcomed!", 100.0, Align::Center, 0.0),
        growing("Welcomed!", 100.0, Align::Left, 0.0),
        growing("Welcomed!", 100.0, Align::Right, 0.0),
        growing("Welcomed!", 100.0, Align::Left, 90.0),
        // Fits already: left as it is.
        growing("Hi", 100.0, Align::Center, 0.0),
        // A paragraph Keynote wraps (with spaces, far wider than its box): left to wrap, its words to shrink.
        growing("Tell it to the people as I'm passing along", 300.0, Align::Center, 0.0),
    ];
    let (c, _) = run(&show(vec![slide(objects)]), &[], &["Arial"]);
    let t = texts(&c.slides[0]);
    let px = |o: &Obj| (o.rect.x * 19.2, o.rect.y * 10.8, o.rect.w * 19.2, o.rect.h * 10.8);
    let near = |a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)| (a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05 && (a.2 - b.2).abs() < 0.05 && (a.3 - b.3).abs() < 0.05;
    let r: Vec<_> = t.iter().map(|(_, o)| px(o)).collect();
    // Centred: about its middle (242); left: from its left edge (192); right: to its right edge (292).
    assert!(near(r[0], (242.0 - want / 2.0, 108.0, want, 540.0)), "{:?}", r[0]);
    assert!(near(r[1], (192.0, 108.0, want, 540.0)), "{:?}", r[1]);
    assert!(near(r[2], (292.0 - want, 108.0, want, 540.0)), "{:?}", r[2]);
    // Turned a quarter clockwise, its left edge is at the top: the middle moves down by half the growth.
    let grow = (want - 100.0) / 2.0;
    assert!(near(r[3], (242.0 - want / 2.0, 108.0 + grow, want, 540.0)), "{:?}", r[3]);
    assert!((t[3].1.rotation - 90.0).abs() < 0.01);
    assert!(near(r[4], (192.0, 108.0, 100.0, 540.0)), "{:?}", r[4]);
    assert!(near(r[5], (192.0, 108.0, 300.0, 540.0)), "{:?}", r[5]);
    // Every growing box shrinks its words rather than cut them.
    assert!(t.iter().all(|(_, o)| o.text_style().is_some_and(|s| s.shrink)));
    // A box that does not grow is left as it was.
    let fixed = obj(ObjectKind::Shape(model::Shape { paras: vec![para(vec![run_of("Welcomed!", "ArialMT")])], ..model::Shape::default() }));
    let (c, _) = run(&show(vec![slide(vec![Object { rect: Rect { w: 100.0, ..fixed.rect }, ..fixed }])]), &[], &["Arial"]);
    let o = texts(&c.slides[0])[0].1;
    assert!(near(px(o), (192.0, 108.0, 100.0, 540.0)) && !o.text_style().unwrap().shrink);
    // Words that cannot be measured leave the box as it is.
    let mut read = |_: &str| None;
    let mut put = |_: &[u8], _: &str| None;
    let c = convert_with(&show(vec![slide(vec![growing("Welcomed!", 100.0, Align::Center, 0.0)])]), &mut read, &mut put, &NO_FONTS, &|| false);
    assert!(near(px(texts(&c.slides[0])[0].1), (192.0, 108.0, 100.0, 540.0)));
}

#[test]
fn columns_become_side_by_side_boxes_filled_in_order() {
    let words = |n: usize| -> Vec<model::Para> { (0..n).map(|k| para(vec![run_of(&format!("line {k}"), "ArialMT")])).collect() };
    let boxed = |paras: Vec<model::Para>, columns: u8| obj(ObjectKind::Shape(model::Shape { paras, columns, column_gap: 48.0, ..model::Shape::default() }));
    let mut many = words(80);
    many[0].before = 30.0;
    let (c, _) = run(&show(vec![slide(vec![boxed(many, 2)]), slide(vec![boxed(words(200), 3)]), slide(vec![boxed(words(6), 2)])]), &[], &["Arial"]);
    let cols = |d: &Design| texts(d).iter().map(|(t, o)| (t.to_string(), o.rect.x * 19.2, o.rect.y * 10.8, o.rect.w * 19.2)).collect::<Vec<_>>();
    // More lines than one column holds: the first column is filled, the rest go on in the second, in order.
    let two = cols(&c.slides[0]);
    assert_eq!(two.len(), 2, "{two:?}");
    assert!(two[0].0.starts_with("line 0
line 1") && two[1].0.ends_with("line 79"), "{two:?}");
    let first = two[0].0.lines().count();
    assert!(first > 1 && first < 80 && first + two[1].0.lines().count() == 80, "{first}");
    // Two columns: 960 wide less a 16-point box gap (the 48-point gap less the renderer's padding), halved.
    let w = (960.0 - 16.0) / 2.0;
    assert!((two[0].1 - 192.0).abs() < 0.05 && (two[1].1 - (192.0 + w + 16.0)).abs() < 0.05 && (two[0].3 - w).abs() < 0.05, "{two:?}");
    assert!(two.iter().all(|(_, _, y, _)| (y - 108.0).abs() < 0.05));
    // The second column starts at its top.
    let ObjKind::Text { paras, .. } = &texts(&c.slides[0])[1].1.kind else { panic!() };
    assert_eq!(paras.first().map_or(0.0, |p| p.before), 0.0);
    // Three columns: the first two are full and the third takes the rest.
    let three = cols(&c.slides[1]);
    assert_eq!(three.len(), 3);
    assert_eq!(three[0].0.lines().count(), three[1].0.lines().count());
    // Words that fit in the first column leave the others empty, as in Keynote.
    assert_eq!(cols(&c.slides[2]).len(), 1);
}

#[test]
fn columns_fill_one_after_another_as_keynote_does() {
    // Four lines in a box three tall: three in the first column, the fourth starts the second.
    assert_eq!(fill(&[1.0, 1.0, 1.0, 1.0], 2, 3.0), [3]);
    // Words that fit leave the second column empty.
    assert_eq!(fill(&[1.0, 1.0], 2, 3.0), Vec::<usize>::new());
    // A paragraph taller than the box still has a column of its own, and the last column takes the rest.
    assert_eq!(fill(&[5.0, 1.0, 1.0, 1.0, 1.0], 2, 3.0), [1]);
    assert_eq!(fill(&[2.0, 2.0, 2.0, 2.0], 3, 3.0), [1, 2]);
    // Numbers that are not numbers are kept safe.
    assert!(fill(&[f32::NAN, 1.0, f32::INFINITY], 2, f32::NAN).len() <= 1);
    assert_eq!(fill(&[], 3, 3.0), Vec::<usize>::new());
}

#[test]
fn a_radial_gradient_spreads_from_its_centre_to_its_radius() {
    let white = Color { r: 255, g: 255, b: 255, a: 255 };
    let radial = |centre: Option<(f32, f32)>, radius: Option<f32>| Gradient { radial: true, stops: vec![Stop { color: black(), at: 0.0 }, Stop { color: white, at: 1.0 }], centre, radius, ..Gradient::default() };
    let red = |img: &image::RgbaImage, x: u32, y: u32| img.get_pixel(x, y)[0];
    // As it was: black in the middle, white at the corners.
    let img = image::load_from_memory(&draw_gradient(&radial(None, None), 200, 100).unwrap()).unwrap().to_rgba8();
    assert!(red(&img, 100, 50) < 5 && red(&img, 0, 0) > 245 && red(&img, 199, 99) > 245);
    // From the bottom-right corner, reaching half the diagonal: black there, white at the top-left, and as far
    // along the bottom edge as up the right one (a circle, not stretched with the box).
    let img = image::load_from_memory(&draw_gradient(&radial(Some((1.0, 1.0)), Some(0.5)), 200, 100).unwrap()).unwrap().to_rgba8();
    assert!(red(&img, 199, 99) < 5 && red(&img, 0, 0) > 245, "{} {}", red(&img, 199, 99), red(&img, 0, 0));
    assert!(red(&img, 149, 99).abs_diff(red(&img, 199, 49)) <= 2);
    // A smaller radius is white sooner.
    let small = image::load_from_memory(&draw_gradient(&radial(Some((1.0, 1.0)), Some(0.2)), 200, 100).unwrap()).unwrap().to_rgba8();
    assert!(red(&small, 120, 99) > 245 && red(&img, 120, 99) < 245);
    // Numbers that are not are the middle, as before.
    let odd = image::load_from_memory(&draw_gradient(&radial(Some((f32::NAN, 0.0)), Some(f32::INFINITY)), 200, 100).unwrap()).unwrap().to_rgba8();
    assert!(red(&odd, 100, 50) < 5);
}

#[test]
fn runs_keep_their_fonts_looks_capitals_and_tabs() {
    // Capitals the style asks for are already in the text (the reader applies them); they come over as they are.
    let mut under = run_of("\t", "ArialMT");
    under.style.underline = true;
    let mut bold = run_of("WELCOME ALL", "Arial-BoldMT");
    bold.style.color = Some(Color { r: 255, g: 0, b: 0, a: 255 });
    let p = para(vec![bold, run_of(" come and see ", "ArialMT"), under, run_of("\tend", "ArialMT")]);
    let (c, _) = run(&show(vec![slide(vec![words(vec![p])])]), &[], &["Arial"]);
    let t = texts(&c.slides[0]);
    let ObjKind::Text { text, style, paras } = &t[0].1.kind else { panic!() };
    assert!(text.starts_with("WELCOME ALL come and see "));
    // The underlined tab is a visible blank; a plain tab stays a tab.
    assert!(text.contains(BLANK) && text.ends_with("\tend"), "{text:?}");
    assert_eq!(style.font, "Arial");
    // 40 pt on a 1920-point slide is 40 px.
    assert_eq!(style.size, 40.0);
    let runs = &paras[0].runs;
    assert_eq!((runs[0].bold, runs[0].color.as_deref()), (Some(true), Some("#ff0000")));
    assert_eq!(runs[2].underline, Some(true));
}

#[test]
fn a_line_break_starts_a_line_and_the_bullet_stays_on_the_first() {
    let mut p = para(vec![run_of("one\ntwo", "ArialMT")]);
    p.bullet = Some("•".into());
    p.before = 10.0;
    p.after = 20.0;
    p.level = 2;
    // A numbered one, and a mark that already ends in a space.
    let mut n = para(vec![run_of("three", "ArialMT")]);
    n.bullet = Some("3.".into());
    let mut spaced = para(vec![run_of("four", "ArialMT")]);
    spaced.bullet = Some("4. ".into());
    let (c, _) = run(&show(vec![slide(vec![words(vec![p, n, spaced])])]), &[], &[]);
    let ObjKind::Text { text, paras, .. } = &texts(&c.slides[0])[0].1.kind else { panic!() };
    // The mark and the words are a tab-like gap apart: Keynote's gap, then the space the app puts there.
    assert_eq!(text, "•\u{2002} one\ntwo\n3.\u{2002} three\n4.  four");
    assert_eq!(paras.iter().map(|p| (p.bullet.as_str(), p.before, p.after, p.level)).collect::<Vec<_>>(), [("•\u{2002}", 10.0, 0.0, 2), ("", 0.0, 20.0, 2), ("3.\u{2002}", 0.0, 0.0, 0), ("4. ", 0.0, 0.0, 0)]);
}

#[test]
fn master_objects_come_first_and_the_cut_falls_on_the_slides_own_top_objects() {
    let mut objects = Vec::new();
    for _ in 0..5 {
        objects.push(Object { from_master: true, ..words(vec![para(vec![run_of("master", "ArialMT")])]) });
    }
    for i in 0..70 {
        objects.push(words(vec![para(vec![run_of(&format!("own {i}"), "ArialMT")])]));
    }
    let (c, _) = run(&show(vec![slide(objects)]), &[], &[]);
    let d = &c.slides[0];
    assert_eq!(d.objects.len(), MAX_OBJECTS);
    let t: Vec<&str> = texts(d).iter().map(|(t, _)| *t).collect();
    // The background, the master's five, then the slide's first 54; its top 16 are cut and counted.
    assert_eq!(&t[..5], ["master"; 5]);
    assert_eq!((t[5], t[58]), ("own 0", "own 53"));
    assert_eq!(c.lost, 16);
}

#[test]
fn what_cannot_be_drawn_is_a_grey_box_and_counted() {
    let mut frog_words = words(vec![para(vec![run_of("ribbit", "ArialMT")])]);
    if let ObjectKind::Shape(s) = &mut frog_words.kind {
        s.outline = KOutline::NotDrawable;
    }
    let objects = vec![obj(ObjectKind::Table), obj(ObjectKind::Chart), obj(ObjectKind::Movie), obj(ObjectKind::Other(9999)), filled(KOutline::NotDrawable), filled(KOutline::Rect), frog_words];
    let (c, _) = run(&show(vec![slide(objects)]), &[], &[]);
    let d = &c.slides[0];
    assert_eq!(d.objects.iter().filter(|o| is_grey(o)).count(), 5);
    assert_eq!(c.lost, 5);
    // The filled rectangle is a filled rectangle; the frog-shaped box without a fill keeps only its words.
    assert!(d.objects.iter().any(|o| matches!(o.kind, ObjKind::Shape { shape: DShape::Rect }) && o.look.fill.as_deref() == Some("#00c800")));
    let (_, frog) = texts(d).into_iter().find(|(t, _)| *t == "ribbit").unwrap();
    assert!(frog.look.fill.is_none());
}

#[test]
fn pictures_are_stored_once_cropped_or_marked_when_they_cannot_be_drawn() {
    let pic = |file: &str, crop: Option<Rect>| obj(ObjectKind::Picture(model::Picture { file: Some(file.into()), crop }));
    let crop = Rect { x: 192.0, y: 108.0, w: 480.0, h: 540.0 };
    let files = [("a.png", png(40, 20)), ("b.pdf", b"%PDF-1.7 not a picture".to_vec()), ("c.png", b"not really a png".to_vec())];
    let one = slide(vec![pic("a.png", None), pic("a.png", Some(crop)), pic("b.pdf", None), pic("c.png", None), pic("gone.png", None)]);
    let two = slide(vec![pic("a.png", None)]);
    let (c, stored) = run(&show(vec![one, two]), &files, &[]);
    // a.png whole (once for both slides) and its left half.
    assert_eq!(stored.len(), 2);
    assert_eq!(stored[0].1, files[0].1);
    let half = image::load_from_memory(&stored[1].1).unwrap();
    assert_eq!((half.width(), half.height()), (20, 20));
    let d = &c.slides[0];
    let pics: Vec<&Obj> = d.objects.iter().filter(|o| matches!(o.kind, ObjKind::Picture { .. })).collect();
    assert_eq!(pics.len(), 2);
    // The cropped one sits where its crop is: the left half of the picture's box.
    assert_eq!((pics[1].rect.x, pics[1].rect.w), (10.0, 25.0));
    // The PDF, the broken file and the missing one are grey boxes.
    assert_eq!((d.objects.iter().filter(|o| is_grey(o)).count(), c.lost), (3, 3));
    assert!(matches!(&c.slides[1].objects[1].kind, ObjKind::Picture { asset, fit: Fit::Stretch } if asset == "asset0.png"));
}

#[test]
fn backgrounds_come_first_and_fill_the_slide() {
    let grad = Gradient { radial: false, stops: vec![Stop { color: black(), at: 0.0 }, Stop { color: Color { r: 255, g: 255, b: 255, a: 255 }, at: 1.0 }], angle: 270.0, ..Gradient::default() };
    let bgs = [None, Some(Fill::Color(Color { r: 1, g: 2, b: 3, a: 255 })), Some(Fill::Gradient(grad)), Some(Fill::Picture(PictureFill { file: Some("t.png".into()), fit: PictureFit::Tile }))];
    let slides = bgs.into_iter().map(|b| Slide { background: b, ..slide(vec![]) }).collect();
    let (c, stored) = run(&show(slides), &[("t.png", png(100, 50))], &[]);
    let first: Vec<&Obj> = c.slides.iter().map(|d| &d.objects[0]).collect();
    assert!(first.iter().all(|o| (o.rect.x, o.rect.y, o.rect.w, o.rect.h) == (0.0, 0.0, 100.0, 100.0)));
    assert_eq!(first[0].look.fill.as_deref(), Some("#ffffff"));
    assert_eq!(first[1].look.fill.as_deref(), Some("#010203"));
    assert!(matches!(first[2].kind, ObjKind::Picture { fit: Fit::Stretch, .. }));
    assert!(matches!(first[3].kind, ObjKind::Picture { .. }));
    // The gradient runs top (its first stop, black) to bottom (white).
    let g = image::load_from_memory(&stored[0].1).unwrap().to_rgba8();
    assert!(g.get_pixel(0, 0)[0] < 10 && g.get_pixel(0, g.height() - 1)[0] > 245);
    // The tile is repeated across the whole slide.
    let t = image::load_from_memory(&stored[1].1).unwrap();
    assert_eq!((t.width(), t.height()), (1920, 1080));
    assert_eq!(c.lost, 0);
}

#[test]
fn a_four_by_three_show_sits_in_the_middle_and_scales() {
    let mut s = show(vec![slide(vec![filled(KOutline::Rect)])]);
    s.size = Size { w: 1024.0, h: 768.0 };
    if let ObjectKind::Shape(_) = s.slides[0].objects[0].kind {
        s.slides[0].objects[0].rect = Rect { x: 0.0, y: 0.0, w: 1024.0, h: 768.0 };
    }
    let (c, _) = run(&s, &[], &[]);
    let r = c.slides[0].objects[1].rect;
    // 1024 x 768 fits 1440 x 1080, 240 px in from each side.
    assert!((r.x - 12.5).abs() < 0.01 && r.y.abs() < 0.01 && (r.w - 75.0).abs() < 0.01 && (r.h - 100.0).abs() < 0.01, "{r:?}");
}

#[test]
fn notes_come_with_their_slides_and_slides_past_the_limit_are_counted() {
    let mut slides: Vec<Slide> = (0..MAX_SLIDES + 3).map(|_| slide(vec![])).collect();
    slides[0].notes = "Pray first".into();
    let mut s = show(slides);
    s.left_out = 2;
    let (c, _) = run(&s, &[], &[]);
    assert_eq!((c.slides.len(), c.left_out), (MAX_SLIDES, 5));
    assert_eq!(c.slides[0].notes, "Pray first");
}

#[test]
fn a_group_places_its_children_by_its_corner() {
    let mut child = filled(KOutline::Rect);
    child.rect = Rect { x: 10.0, y: 20.0, w: 100.0, h: 100.0 };
    let mut g = obj(ObjectKind::Group(vec![child]));
    g.rect = Rect { x: 960.0, y: 540.0, w: 200.0, h: 200.0 };
    let (c, _) = run(&show(vec![slide(vec![g])]), &[], &[]);
    let r = c.slides[0].objects[1].rect;
    assert!((r.x - 970.0 / 19.2).abs() < 0.01 && (r.y - 560.0 / 10.8).abs() < 0.01, "{r:?}");
}

#[test]
fn a_turned_group_turns_its_children_about_its_middle() {
    let mut child = filled(KOutline::Rect);
    child.rect = Rect { x: 0.0, y: 0.0, w: 50.0, h: 50.0 };
    let mut g = obj(ObjectKind::Group(vec![child]));
    g.rect = Rect { x: 100.0, y: 100.0, w: 200.0, h: 200.0 };
    g.rotation = 90.0;
    let (c, _) = run(&show(vec![slide(vec![g])]), &[], &[]);
    let o = &c.slides[0].objects[1];
    // A quarter turn clockwise takes the group's top-left corner to its top-right: (250, 100), turned with it.
    let r = o.rect;
    assert!((r.x - 250.0 / 19.2).abs() < 0.01 && (r.y - 100.0 / 10.8).abs() < 0.01, "{r:?}");
    assert!((o.rotation - 90.0).abs() < 0.01, "{}", o.rotation);
}

#[test]
fn many_crops_of_one_picture_decode_it_once_and_stop_at_the_limit() {
    let pic = |w: f32| obj(ObjectKind::Picture(model::Picture { file: Some("a.png".into()), crop: Some(Rect { x: 192.0, y: 108.0, w, h: 540.0 }) }));
    // 30 crops a point apart, then one a twentieth of a point from the first (the same to the eye).
    let mut objects: Vec<Object> = (0..30).map(|i| pic(480.0 - i as f32)).collect();
    objects.push(pic(480.05));
    let file = png(40, 20);
    let (mut reads, mut stored) = (0usize, 0usize);
    let mut files = |n: &str| {
        reads += 1;
        (n == "a.png").then(|| file.clone())
    };
    let mut put = |_: &[u8], ext: &str| {
        stored += 1;
        Some(format!("asset{stored}.{ext}"))
    };
    let c = convert_with(&show(vec![slide(objects)]), &mut files, &mut put, &NO_FONTS, &|| false);
    assert_eq!(reads, 1);
    assert_eq!(stored, MAX_CROPS_PER_PICTURE as usize);
    // The crops past the limit are grey boxes, counted.
    assert_eq!(c.lost, 30 - MAX_CROPS_PER_PICTURE as usize);
}

#[test]
fn a_cancelled_import_reads_nothing_more() {
    let p = obj(ObjectKind::Picture(model::Picture { file: Some("a.png".into()), crop: None }));
    let file = png(40, 20);
    let mut reads = 0;
    let mut files = |_: &str| {
        reads += 1;
        Some(file.clone())
    };
    let mut put = |_: &[u8], _: &str| Some(String::from("asset0.png"));
    let c = convert_with(&show(vec![slide(vec![p.clone()]), slide(vec![p])]), &mut files, &mut put, &NO_FONTS, &|| true);
    assert!(c.slides.is_empty());
    assert_eq!(reads, 0);
}

#[test]
fn a_box_past_the_apps_line_and_run_limits_keeps_its_looks() {
    // 501 lines: the first red, then l1 to l500.
    let mut red = run_of("first ", "ArialMT");
    red.style.color = Some(Color { r: 255, g: 0, b: 0, a: 255 });
    let rest: Vec<String> = (1..=500).map(|i| format!("l{i}")).collect();
    let long = para(vec![red, run_of(&format!("\n{}", rest.join("\n")), "ArialMT")]);
    // One line of 201 words, each its own colour.
    let colours: Vec<model::Run> = (0..201u8)
        .map(|i| {
            let mut r = run_of(&format!("w{i} "), "ArialMT");
            r.style.color = Some(Color { r: i, g: 0, b: 0, a: 255 });
            r
        })
        .collect();
    let (c, _) = run(&show(vec![slide(vec![words(vec![long]), words(vec![para(colours)])])]), &[], &["Arial"]);
    let t = texts(&c.slides[0]);
    assert_eq!(t.len(), 2);
    for (text, o) in &t {
        let ObjKind::Text { paras, .. } = &o.kind else { panic!() };
        assert!(!paras.is_empty(), "the looks were dropped");
        assert_eq!(crate::design::rich::plain(paras), *text);
    }
    let ObjKind::Text { text, paras, .. } = &t[0].1.kind else { panic!() };
    // The last line takes the one past the limit; no words are lost.
    assert_eq!(paras.len(), MAX_LINES);
    assert!(text.ends_with("l499 l500"), "{:?}", &text[text.len() - 20..]);
    let ObjKind::Text { text, paras, .. } = &t[1].1.kind else { panic!() };
    assert_eq!(paras[0].runs.len(), MAX_LINE_RUNS);
    assert!(text.contains("w199 w200"));
}

/// Every real file converts without trouble: `(file, slides, pictures stored, objects lost)` (sample-b's four non-rectangle shapes and sample-c's table are the lost ones; a picture used twice is stored once, and so are sample-f.key's two
/// crops of one picture that differ by less than a thousandth).
#[test]
fn real_keynote_files_convert() {
    let Some(dir) = std::env::var_os("RP_KEYNOTE_SAMPLES") else { return };
    let dir = std::path::PathBuf::from(dir);
    let wants = [
        ("sample-a.key", 2, 1, 0),
        ("sample-b.key", 13, 7, 4),
        ("sample-c.key", 2, 0, 1),
        ("sample-d.key", 11, 17, 0),
        ("sample-e.key", 127, 1, 0),
        ("sample-f.key", 116, 1, 0),
    ];
    let has = |n: &str, _: bool, _: bool| ["Arial", "Calibri", "Segoe Print", "Comic Sans MS", "Georgia"].contains(&n);
    let windows = Typeset { has: &has, width: &half_wide };
    for (file, slides, pictures, lost) in wants {
        let (show, mut media) = super::super::read_path(&dir.join(file)).unwrap_or_else(|e| panic!("{file}: {e:?}"));
        let mut stored: Vec<(String, usize)> = Vec::new();
        let mut put = |b: &[u8], ext: &str| {
            let id = format!("asset{}.{ext}", stored.len());
            stored.push((id.clone(), b.len()));
            Some(id)
        };
        let mut files = |name: &str| media.bytes(name);
        let c = convert_with(&show, &mut files, &mut put, &windows, &|| false);
        // With this computer's own fonts and measuring, as an import runs: the same slides, nothing more lost.
        let mut keep = |_: &[u8], ext: &str| Some(format!("asset.{ext}"));
        let here = convert(&show, &mut media, &mut keep, &|| false);
        assert_eq!((here.slides.len(), here.lost), (c.slides.len(), c.lost), "{file}");
        let used: std::collections::HashSet<String> = c.slides.iter().flat_map(|d| d.assets()).collect();
        eprintln!("{file}: {} slides, {} stored, {} used, {} lost, {} left out", c.slides.len(), stored.len(), used.len(), c.lost, c.left_out);
        assert_eq!((c.slides.len(), c.left_out), (slides.min(MAX_SLIDES), slides.saturating_sub(MAX_SLIDES)), "{file}");
        assert_eq!((stored.len(), c.lost), (pictures, lost), "{file}");
        // Everything stored is used, nothing stored is empty, and every slide is drawable as it stands.
        assert!(stored.iter().all(|(id, n)| *n > 0 && used.contains(id)), "{file}");
        for d in &c.slides {
            let mut again = d.clone();
            assert!(!again.sanitise(), "{file}: a slide was not sanitised");
            assert!(!d.objects.is_empty() && d.objects.len() <= MAX_OBJECTS, "{file}");
            // No Mac-only family is left where this computer has a stand-in.
            for o in &d.objects {
                if let Some(st) = o.text_style() {
                    assert!(!["Helvetica", "Helvetica Neue", "Chalkduster", "Noteworthy", "Marker Felt"].contains(&st.font.as_str()), "{file}: {}", st.font);
                }
            }
        }
    }
}
