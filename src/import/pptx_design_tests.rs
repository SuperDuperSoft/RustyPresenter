use super::*;
use std::io::{Cursor, Write};
use crate::design::{Transition, TransitionKind};

const NS: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main""#;
const RT: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

fn zip_of(entries: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut w = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, data) in entries {
        w.start_file(name.as_str(), opts).unwrap();
        w.write_all(data).unwrap();
    }
    w.finish().unwrap().into_inner()
}

fn rels(list: &[(&str, &str, &str)]) -> String {
    let r: String = list.iter().map(|(id, ty, target)| format!(r#"<Relationship Id="{id}" Type="{RT}/{ty}" Target="{target}"/>"#)).collect();
    format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{r}</Relationships>"#)
}

const THEME: &str = r#"<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="Office"><a:themeElements>
<a:clrScheme name="Church"><a:dk1><a:sysClr val="windowText" lastClr="000000"/></a:dk1><a:lt1><a:sysClr val="window" lastClr="FFFFFF"/></a:lt1>
<a:dk2><a:srgbClr val="1F2A44"/></a:dk2><a:lt2><a:srgbClr val="E7E6E6"/></a:lt2><a:accent1><a:srgbClr val="4472C4"/></a:accent1><a:accent2><a:srgbClr val="ED7D31"/></a:accent2>
<a:accent3><a:srgbClr val="A5A5A5"/></a:accent3><a:accent4><a:srgbClr val="FFC000"/></a:accent4><a:accent5><a:srgbClr val="5B9BD5"/></a:accent5><a:accent6><a:srgbClr val="70AD47"/></a:accent6>
<a:hlink><a:srgbClr val="0563C1"/></a:hlink><a:folHlink><a:srgbClr val="954F72"/></a:folHlink></a:clrScheme>
<a:fontScheme name="Office"><a:majorFont><a:latin typeface="Georgia"/></a:majorFont><a:minorFont><a:latin typeface="Calibri"/></a:minorFont></a:fontScheme>
</a:themeElements></a:theme>"#;

/// A master like PowerPoint's: dark-blue background, title (44 pt, major font, tx2) and body (bullets, 28 pt).
fn master() -> String {
    format!(r#"<p:sldMaster {NS}><p:cSld><p:bg><p:bgPr><a:solidFill><a:schemeClr val="tx2"/></a:solidFill><a:effectLst/></p:bgPr></p:bg><p:spTree>
<p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>
<p:sp><p:nvSpPr><p:cNvPr id="2" name="Title Placeholder 1"/><p:cNvSpPr><a:spLocks noGrp="1"/></p:cNvSpPr><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr>
<p:spPr><a:xfrm><a:off x="838200" y="365125"/><a:ext cx="10515600" cy="1325563"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr>
<p:txBody><a:bodyPr anchor="ctr"><a:normAutofit/></a:bodyPr><a:lstStyle/><a:p><a:r><a:rPr lang="en-US"/><a:t>Click to edit Master title style</a:t></a:r></a:p></p:txBody></p:sp>
<p:sp><p:nvSpPr><p:cNvPr id="3" name="Text Placeholder 2"/><p:cNvSpPr/><p:nvPr><p:ph type="body" idx="1"/></p:nvPr></p:nvSpPr>
<p:spPr><a:xfrm><a:off x="838200" y="1825625"/><a:ext cx="10515600" cy="4351338"/></a:xfrm></p:spPr>
<p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>Edit Master text styles</a:t></a:r></a:p></p:txBody></p:sp>
<p:pic><p:nvPicPr><p:cNvPr id="7" name="Logo" descr="Church logo"/><p:cNvPicPr/><p:nvPr userDrawn="1"/></p:nvPicPr>
<p:blipFill><a:blip r:embed="rId3"/><a:stretch><a:fillRect/></a:stretch></p:blipFill>
<p:spPr><a:xfrm><a:off x="11277600" y="6096000"/><a:ext cx="609600" cy="609600"/></a:xfrm><a:prstGeom prst="rect"/></p:spPr></p:pic>
</p:spTree></p:cSld>
<p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/>
<p:sldLayoutIdLst><p:sldLayoutId id="2147483649" r:id="rId1"/></p:sldLayoutIdLst>
<p:txStyles>
<p:titleStyle><a:lvl1pPr algn="l"><a:defRPr sz="4400" kern="1200"><a:solidFill><a:schemeClr val="bg1"/></a:solidFill><a:latin typeface="+mj-lt"/></a:defRPr></a:lvl1pPr></p:titleStyle>
<p:bodyStyle><a:lvl1pPr marL="228600" indent="-228600" algn="l"><a:buFont typeface="Arial"/><a:buChar char="&#8226;"/><a:defRPr sz="2800"><a:solidFill><a:schemeClr val="bg1"><a:lumMod val="85000"/></a:schemeClr></a:solidFill><a:latin typeface="+mn-lt"/></a:defRPr></a:lvl1pPr>
<a:lvl2pPr marL="685800" indent="-228600" algn="l"><a:buChar char="&#8226;"/><a:defRPr sz="2400"><a:solidFill><a:schemeClr val="bg1"/></a:solidFill><a:latin typeface="+mn-lt"/></a:defRPr></a:lvl2pPr></p:bodyStyle>
<p:otherStyle><a:lvl1pPr><a:defRPr sz="1800"/></a:lvl1pPr></p:otherStyle>
</p:txStyles></p:sldMaster>"#)
}

/// "Title and Content", which moves the title down a little; it shows the master's logo.
fn layout() -> String {
    format!(r#"<p:sldLayout {NS} type="obj" preserve="1"><p:cSld name="Title and Content"><p:spTree>
<p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>
<p:sp><p:nvSpPr><p:cNvPr id="2" name="Title 1"/><p:cNvSpPr><a:spLocks noGrp="1"/></p:cNvSpPr><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr>
<p:spPr><a:xfrm><a:off x="838200" y="685800"/><a:ext cx="10515600" cy="1325563"/></a:xfrm></p:spPr><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>Click to edit</a:t></a:r></a:p></p:txBody></p:sp>
<p:sp><p:nvSpPr><p:cNvPr id="3" name="Content Placeholder 2"/><p:cNvSpPr><a:spLocks noGrp="1"/></p:cNvSpPr><p:nvPr><p:ph idx="1"/></p:nvPr></p:nvSpPr><p:spPr/>
<p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:pPr lvl="0"/><a:r><a:t>Edit</a:t></a:r></a:p></p:txBody></p:sp>
</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>"#)
}

fn sp(id: u32, name: &str, nv_pr: &str, sp_pr: &str, body: &str) -> String {
    let tx = if body.is_empty() { String::new() } else { format!("<p:txBody><a:bodyPr/><a:lstStyle/>{body}</p:txBody>") };
    format!(r#"<p:sp><p:nvSpPr><p:cNvPr id="{id}" name="{name}"/><p:cNvSpPr/><p:nvPr>{nv_pr}</p:nvPr></p:nvSpPr><p:spPr>{sp_pr}</p:spPr>{tx}</p:sp>"#)
}

fn xf(x: i64, y: i64, cx: i64, cy: i64) -> String { format!(r#"<a:xfrm><a:off x="{x}" y="{y}"/><a:ext cx="{cx}" cy="{cy}"/></a:xfrm>"#) }

fn slide_xml(shapes: &str, extra: &str) -> String {
    format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:sld {NS}><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>{shapes}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>{extra}</p:sld>"#)
}

fn png(w: u32, h: u32) -> Vec<u8> {
    let img = image::RgbaImage::from_fn(w, h, |x, _| if x < w / 2 { image::Rgba([255, 0, 0, 255]) } else { image::Rgba([0, 0, 255, 255]) });
    let mut out = Vec::new();
    img.write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png).unwrap();
    out
}

/// A presentation of `slides` (each: slide XML, extra slide rels), shown in the given order, `size` in EMU.
fn pptx(slides: &[(String, Vec<(&str, &str, &str)>)], order: &[usize], size: (i64, i64)) -> Vec<u8> { pptx_with(slides, order, size, vec![]) }

/// `pptx` with more parts.
fn pptx_with(slides: &[(String, Vec<(&str, &str, &str)>)], order: &[usize], size: (i64, i64), more: Vec<(String, Vec<u8>)>) -> Vec<u8> {
    let list: String = order.iter().map(|i| format!(r#"<p:sldId id="{}" r:id="rId{}"/>"#, 256 + i, 10 + i)).collect();
    let pres = format!(r#"<p:presentation {NS}><p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst><p:sldIdLst>{list}</p:sldIdLst><p:sldSz cx="{}" cy="{}"/><p:notesSz cx="6858000" cy="9144000"/>
<p:defaultTextStyle><a:lvl1pPr algn="l"><a:defRPr sz="1800"><a:solidFill><a:schemeClr val="tx1"/></a:solidFill><a:latin typeface="+mn-lt"/></a:defRPr></a:lvl1pPr></p:defaultTextStyle></p:presentation>"#, size.0, size.1);
    let mut pres_rels = vec![("rId1".to_string(), "slideMaster", "slideMasters/slideMaster1.xml".to_string())];
    for i in 0..slides.len() { pres_rels.push((format!("rId{}", 10 + i), "slide", format!("slides/slide{}.xml", i + 1))) }
    let pr: Vec<(&str, &str, &str)> = pres_rels.iter().map(|(a, b, c)| (a.as_str(), *b, c.as_str())).collect();
    let mut all: Vec<(String, Vec<u8>)> = vec![
        ("[Content_Types].xml".into(), br#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Override PartName="/ppt/presentation.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"/></Types>"#.to_vec()),
        ("ppt/presentation.xml".into(), pres.into_bytes()),
        ("ppt/_rels/presentation.xml.rels".into(), rels(&pr).into_bytes()),
        ("ppt/slideMasters/slideMaster1.xml".into(), master().into_bytes()),
        ("ppt/slideMasters/_rels/slideMaster1.xml.rels".into(), rels(&[("rId1", "slideLayout", "../slideLayouts/slideLayout1.xml"), ("rId2", "theme", "../theme/theme1.xml"), ("rId3", "image", "../media/logo.png")]).into_bytes()),
        ("ppt/slideLayouts/slideLayout1.xml".into(), layout().into_bytes()),
        ("ppt/slideLayouts/_rels/slideLayout1.xml.rels".into(), rels(&[("rId1", "slideMaster", "../slideMasters/slideMaster1.xml")]).into_bytes()),
        ("ppt/theme/theme1.xml".into(), THEME.as_bytes().to_vec()),
        ("ppt/media/logo.png".into(), png(4, 4)),
        ("ppt/media/photo.png".into(), png(100, 50)),
        ("ppt/media/clip.mp4".into(), b"not really a video".to_vec()),
        ("ppt/media/old.emf".into(), b"emf".to_vec()),
    ];
    for (i, (xml, extra)) in slides.iter().enumerate() {
        all.push((format!("ppt/slides/slide{}.xml", i + 1), xml.clone().into_bytes()));
        let mut r = vec![("rId1", "slideLayout", "../slideLayouts/slideLayout1.xml")];
        r.extend(extra.iter().copied());
        all.push((format!("ppt/slides/_rels/slide{}.xml.rels", i + 1), rels(&r).into_bytes()));
    }
    all.extend(more);
    zip_of(&all)
}

/// Runs `convert`, keeping what was put in the store as (asset, bytes).
fn run(file: Vec<u8>) -> (Converted, Vec<(AssetId, Vec<u8>)>) {
    let mut stored = Vec::new();
    let mut put = |b: &[u8], ext: &str| { let id = format!("asset{}.{ext}", stored.len()); stored.push((id.clone(), b.to_vec())); Some(id) };
    let c = convert(Cursor::new(file), &mut put).expect("reads");
    (c, stored)
}

fn texts(d: &Design) -> Vec<(&str, &TextStyle, PctRect)> {
    d.objects.iter().filter_map(|o| match &o.kind { ObjKind::Text { text, style, .. } => Some((text.as_str(), style, o.rect)), _ => None }).collect()
}

fn near(a: f32, b: f32) -> bool { (a - b).abs() < 0.05 }

#[test]
fn placeholders_take_place_and_style_from_layout_and_master() {
    let title = sp(2, "Title 1", r#"<p:ph type="title"/>"#, "", r#"<a:p><a:r><a:rPr lang="en-US"/><a:t>Welcome Home</a:t></a:r></a:p>"#);
    let body = sp(3, "Content Placeholder 2", r#"<p:ph idx="1"/>"#, "", r#"<a:p><a:r><a:rPr lang="en-US"/><a:t>Coffee after the service</a:t></a:r></a:p><a:p><a:pPr lvl="1"/><a:r><a:rPr lang="en-US"/><a:t>in the hall</a:t></a:r></a:p><a:p><a:pPr><a:buNone/></a:pPr><a:r><a:t>All welcome</a:t></a:r></a:p>"#);
    let (c, stored) = run(pptx(&[(slide_xml(&(title + &body), ""), vec![])], &[0], (12_192_000, 6_858_000)));
    let d = &c.slides[0];
    // The master's background (tx2 → dk2), then its logo, then the slide's words.
    assert_eq!(d.objects[0].look.fill.as_deref(), Some("#1f2a44"));
    assert_eq!(d.objects[0].rect, PctRect::new(0.0, 0.0, 100.0, 100.0));
    assert!(matches!(&d.objects[1].kind, ObjKind::Picture { asset, fit: Fit::Stretch } if asset == &stored[0].0), "the master's logo");
    let t = texts(d);
    assert_eq!(t.len(), 2);
    let (words, style, rect) = t[0];
    assert_eq!(words, "Welcome Home");
    // The layout's place: 838200/12192000 = 6.875 %, 685800/6858000 = 10 %.
    assert!(near(rect.x, 6.875) && near(rect.y, 10.0) && near(rect.w, 86.25), "{rect:?}");
    assert_eq!((style.font.as_str(), style.size, style.color.as_str()), ("Georgia", 88.0, "#ffffff"), "44 pt is 88 px on a 1080 slide");
    assert_eq!((style.align, style.valign, style.shrink), (HAlign::Left, VAlign::Middle, true));
    let (words, style, rect) = t[1];
    assert_eq!(words, "• Coffee after the service\n• in the hall\nAll welcome");
    assert!(near(rect.y, 1825625.0 / 6858000.0 * 100.0), "the master's place when the layout has none: {rect:?}");
    assert_eq!((style.font.as_str(), style.size, style.color.as_str(), style.valign), ("Calibri", 56.0, "#d9d9d9", VAlign::Top), "white at 85 % brightness");
    assert_eq!(c.lost, 0);
}

#[test]
fn runs_bring_their_own_look_and_the_box_takes_the_most_used() {
    let body = r#"<a:p><a:pPr algn="ctr"/><a:r><a:rPr lang="en-US" sz="3200" b="1"><a:solidFill><a:srgbClr val="FFC000"/></a:solidFill><a:latin typeface="Montserrat"/></a:rPr><a:t>Sunday Service</a:t></a:r><a:r><a:rPr lang="en-US" sz="3200" i="1"/><a:t> 10am</a:t></a:r></a:p>"#;
    let tb = sp(4, "TextBox 3", "", &(xf(0, 0, 6_096_000, 3_429_000) + r#"<a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/>"#), body);
    let (c, _) = run(pptx(&[(slide_xml(&tb.replace("<p:cNvSpPr/>", r#"<p:cNvSpPr txBox="1"/>"#), ""), vec![])], &[0], (12_192_000, 6_858_000)));
    let t = texts(&c.slides[0]);
    let (words, st, rect) = t[0];
    assert_eq!(words, "Sunday Service 10am");
    assert_eq!(rect, PctRect::new(0.0, 0.0, 50.0, 50.0));
    assert_eq!((st.font.as_str(), st.size, st.color.as_str(), st.bold, st.italic, st.align), ("Montserrat", 64.0, "#ffc000", true, false, HAlign::Center));
    assert!(!st.shrink, "PowerPoint's text box does not shrink its words");
    assert!(c.slides[0].objects.iter().find(|o| matches!(o.kind, ObjKind::Text { .. })).unwrap().look.fill.is_none());
}

#[test]
fn shapes_lines_and_their_fills_come_over() {
    let shapes = [
        sp(5, "Oval", "", &(xf(1_219_200, 685_800, 2_438_400, 1_371_600) + r#"<a:prstGeom prst="ellipse"/><a:solidFill><a:srgbClr val="FF0000"><a:alpha val="50000"/></a:srgbClr></a:solidFill><a:ln w="25400"><a:solidFill><a:schemeClr val="accent1"/></a:solidFill></a:ln>"#), r#"<a:p><a:r><a:t>Joy</a:t></a:r></a:p>"#),
        // PowerPoint's default shape: its look comes from the style references.
        format!(r#"<p:sp><p:nvSpPr><p:cNvPr id="6" name="Rounded Rectangle 5"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr>{}<a:prstGeom prst="roundRect"><a:avLst/></a:prstGeom></p:spPr><p:style><a:lnRef idx="2"><a:schemeClr val="accent1"><a:shade val="50000"/></a:schemeClr></a:lnRef><a:fillRef idx="1"><a:schemeClr val="accent1"/></a:fillRef><a:effectRef idx="0"><a:schemeClr val="accent1"/></a:effectRef><a:fontRef idx="minor"><a:schemeClr val="lt1"/></a:fontRef></p:style><p:txBody><a:bodyPr rtlCol="0" anchor="ctr"/><a:lstStyle/><a:p><a:pPr algn="ctr"/><a:r><a:rPr lang="en-US"/><a:t>Give</a:t></a:r></a:p></p:txBody></p:sp>"#, xf(0, 0, 1_219_200, 685_800)),
        format!(r#"<p:cxnSp><p:nvCxnSpPr><p:cNvPr id="7" name="Straight Connector 6"/><p:cNvCxnSpPr/><p:nvPr/></p:nvCxnSpPr><p:spPr><a:xfrm flipV="1"><a:off x="0" y="0"/><a:ext cx="6096000" cy="3429000"/></a:xfrm><a:prstGeom prst="line"/><a:ln w="38100"><a:solidFill><a:srgbClr val="00FF00"/></a:solidFill></a:ln></p:spPr></p:cxnSp>"#),
        format!(r#"<p:cxnSp><p:nvCxnSpPr><p:cNvPr id="8" name="Arrow 7"/><p:cNvCxnSpPr/><p:nvPr/></p:nvCxnSpPr><p:spPr>{}<a:prstGeom prst="straightConnector1"/><a:ln w="12700"><a:solidFill><a:srgbClr val="000000"/></a:solidFill><a:tailEnd type="triangle"/></a:ln></p:spPr></p:cxnSp>"#, xf(0, 3_429_000, 6_096_000, 0)),
        sp(9, "Heart", "", &(xf(0, 0, 1_219_200, 1_219_200) + r#"<a:prstGeom prst="heart"/><a:solidFill><a:srgbClr val="FF00FF"/></a:solidFill>"#), ""),
        sp(10, "Rotated", "", &(r#"<a:xfrm rot="2700000"><a:off x="0" y="0"/><a:ext cx="1219200" cy="1219200"/></a:xfrm><a:prstGeom prst="triangle"/><a:solidFill><a:srgbClr val="FFFFFF"/></a:solidFill>"#.to_string()), ""),
    ].concat();
    let (c, _) = run(pptx(&[(slide_xml(&shapes, ""), vec![])], &[0], (12_192_000, 6_858_000)));
    let objs = &c.slides[0].objects[2..];
    // The oval and its words over it.
    assert!(matches!(objs[0].kind, ObjKind::Shape { shape: Shape::Ellipse }));
    assert_eq!(objs[0].look.fill.as_deref(), Some("#ff000080"), "half see-through");
    assert_eq!(objs[0].look.outline, Some(Outline { color: "#4472c4".into(), width: 4.0 }));
    assert!(matches!(&objs[1].kind, ObjKind::Text { text, .. } if text == "Joy") && objs[1].rect == objs[0].rect);
    // The rounded box: one text object with the style's fill, outline and font colour.
    let ObjKind::Text { text, style, .. } = &objs[2].kind else { panic!("{:?}", objs[2].kind) };
    assert_eq!((text.as_str(), style.color.as_str(), style.valign), ("Give", "#ffffff", VAlign::Middle));
    assert_eq!(objs[2].look.fill.as_deref(), Some("#4472c4"));
    assert_eq!(objs[2].look.outline.as_ref().map(|o| o.color.as_str()), Some("#223962"));
    assert!(objs[2].look.radius > 10.0);
    // The line runs from bottom left to top right (flipped), 3 pt wide.
    assert_eq!(objs[3].kind, ObjKind::Path { points: vec![(0.0, 1.0), (1.0, 0.0)], width: 6.0, color: "#00ff00".into() });
    // A flat line with an arrow head is the room's arrow.
    assert!(matches!(objs[4].kind, ObjKind::Shape { shape: Shape::Arrow }) && objs[4].look.outline.is_some());
    // A heart has no match: a box in its colour, and counted.
    assert!(matches!(objs[5].kind, ObjKind::Shape { shape: Shape::Rect }) && objs[5].look.fill.as_deref() == Some("#ff00ff"));
    assert_eq!(objs[6].rotation, 45.0);
    assert_eq!(c.lost, 1);
}

#[test]
fn pictures_are_stored_cropped_and_unknown_things_become_grey_boxes() {
    let pic = |id: u32, rid: &str, crop: &str, nv: &str| format!(r#"<p:pic><p:nvPicPr><p:cNvPr id="{id}" name="Picture {id}" descr="Pastor Dave"/><p:cNvPicPr/><p:nvPr>{nv}</p:nvPr></p:nvPicPr><p:blipFill><a:blip r:embed="{rid}"><a:alphaModFix amt="60000"/></a:blip>{crop}<a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr>{}<a:prstGeom prst="rect"/></p:spPr></p:pic>"#, xf(0, 0, 6_096_000, 3_429_000));
    let table = format!(r#"<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id="20" name="Table 19"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="6096000" y="3429000"/><a:ext cx="6096000" cy="3429000"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tr h="370840"><a:tc><a:txBody><a:bodyPr/><a:p><a:r><a:t>Time</a:t></a:r></a:p></a:txBody></a:tc><a:tc><a:txBody><a:bodyPr/><a:p><a:r><a:t>Event</a:t></a:r></a:p></a:txBody></a:tc></a:tr><a:tr h="370840"><a:tc><a:txBody><a:bodyPr/><a:p><a:r><a:t>9am</a:t></a:r></a:p></a:txBody></a:tc><a:tc><a:txBody><a:bodyPr/><a:p><a:r><a:t>Prayer</a:t></a:r></a:p></a:txBody></a:tc></a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"#);
    let video = r#"<a:videoFile r:link="rId4"/><p:extLst><p:ext uri="{DAA4B4D4-6D71-4841-9C94-3DE7FCFB9230}"><p14:media xmlns:p14="http://schemas.microsoft.com/office/powerpoint/2010/main" r:embed="rId4"/></p:ext></p:extLst>"#;
    let shapes = [pic(30, "rId2", r#"<a:srcRect l="50000"/>"#, ""), pic(31, "rId3", "", ""), table, pic(32, "rId2", "", video)].concat();
    let slide = slide_xml(&shapes, "");
    let (c, stored) = run(pptx(&[(slide, vec![("rId2", "image", "../media/photo.png"), ("rId3", "image", "../media/old.emf"), ("rId4", "video", "../media/clip.mp4")])], &[0], (12_192_000, 6_858_000)));
    let objs = &c.slides[0].objects[2..];
    let ObjKind::Picture { asset, .. } = &objs[0].kind else { panic!() };
    let cut = image::load_from_memory(&stored.iter().find(|(a, _)| a == asset).unwrap().1).unwrap();
    assert_eq!((cut.width(), cut.height()), (50, 50), "the left half cut off");
    assert_eq!(cut.to_rgba8().get_pixel(0, 0).0, [0, 0, 255, 255]);
    assert_eq!(objs[0].opacity, 60);
    // A picture we can't draw (EMF) and the table: grey boxes with the description, and the table's words.
    assert!(matches!(&objs[1].kind, ObjKind::Text { text, .. } if text == "Pastor Dave"), "{:?}", objs[1].kind);
    assert_eq!(objs[1].look.fill.as_deref(), Some("#4b5563"), "the same grey box as the .odp import's");
    // The table is a table now (its words and look: `tables_keep_their_grid_words_fills_and_borders`).
    let ObjKind::Table { table } = &objs[2].kind else { panic!("{:?}", objs[2].kind) };
    assert_eq!(table.text(), "Time\tEvent\n9am\tPrayer");
    assert!(near(objs[2].rect.x, 50.0) && near(objs[2].rect.y, 50.0));
    // The video, with its picture as the still.
    let ObjKind::Video { asset, thumb: Some(_), .. } = &objs[3].kind else { panic!("{:?}", objs[3].kind) };
    assert!(asset.ends_with(".mp4"));
    assert_eq!(c.lost, 1, "only the EMF picture");
}

#[test]
fn groups_are_flattened_through_their_frame() {
    // The group's children are drawn at half size: their 0..2438400 frame is 0..1219200 on the slide, at 1219200.
    let group = format!(r#"<p:grpSp><p:nvGrpSpPr><p:cNvPr id="40" name="Group 39"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x="1219200" y="685800"/><a:ext cx="1219200" cy="685800"/><a:chOff x="0" y="0"/><a:chExt cx="2438400" cy="1371600"/></a:xfrm></p:grpSpPr>{}{}</p:grpSp>"#,
        sp(41, "A", "", &(xf(0, 0, 1_219_200, 685_800) + r#"<a:prstGeom prst="rect"/><a:solidFill><a:srgbClr val="111111"/></a:solidFill>"#), ""),
        sp(42, "B", "", &(xf(1_219_200, 685_800, 1_219_200, 685_800) + r#"<a:prstGeom prst="rect"/><a:solidFill><a:srgbClr val="222222"/></a:solidFill>"#), ""));
    let (c, _) = run(pptx(&[(slide_xml(&group, ""), vec![])], &[0], (12_192_000, 6_858_000)));
    let objs = &c.slides[0].objects[2..];
    let r = |i: usize| objs[i].rect;
    assert!(near(r(0).x, 10.0) && near(r(0).y, 10.0) && near(r(0).w, 5.0) && near(r(0).h, 5.0), "{:?}", r(0));
    assert!(near(r(1).x, 15.0) && near(r(1).y, 15.0), "{:?}", r(1));
}

#[test]
fn a_four_by_three_slide_sits_in_the_middle() {
    let tb = sp(4, "TextBox", "", &(xf(0, 0, 9_144_000, 6_858_000) + r#"<a:prstGeom prst="rect"/>"#), r#"<a:p><a:r><a:rPr sz="2400"/><a:t>Hi</a:t></a:r></a:p>"#);
    let (c, _) = run(pptx(&[(slide_xml(&tb, ""), vec![])], &[0], (9_144_000, 6_858_000)));
    let (_, st, rect) = texts(&c.slides[0])[0];
    assert!(near(rect.x, 12.5) && near(rect.w, 75.0) && near(rect.h, 100.0), "{rect:?}");
    assert_eq!(st.size, 48.0, "24 pt on a 7.5 inch high slide shown 1080 high");
}

#[test]
fn slides_come_in_show_order_with_notes_backgrounds_and_transitions() {
    let notes = r#"<p:notes xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"><p:cSld><p:spTree><p:sp><p:nvSpPr><p:cNvPr id="3" name="Notes"/><p:cNvSpPr/><p:nvPr><p:ph type="body" idx="1"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:p><a:r><a:t>Pray first</a:t></a:r></a:p></p:txBody></p:sp></p:spTree></p:cSld></p:notes>"#;
    let picture_bg = format!(r#"<?xml version="1.0"?><p:sld {NS} showMasterSp="0"><p:cSld><p:bg><p:bgPr><a:blipFill><a:blip r:embed="rId2"/><a:stretch/></a:blipFill></p:bgPr></p:bg><p:spTree/></p:cSld><p:transition spd="slow"><p:cover dir="l"/></p:transition></p:sld>"#);
    let hidden = format!(r#"<?xml version="1.0"?><p:sld {NS} show="0"><p:cSld><p:spTree/></p:cSld></p:sld>"#);
    let first = slide_xml("", "");
    let more = vec![("ppt/notesSlides/notesSlide1.xml".to_string(), notes.as_bytes().to_vec())];
    let file = pptx_with(&[(first, vec![("rId3", "notesSlide", "../notesSlides/notesSlide1.xml")]), (picture_bg, vec![("rId2", "image", "../media/photo.png")]), (hidden, vec![])], &[1, 2, 0], (12_192_000, 6_858_000), more);
    let (c, _) = run(file);
    assert_eq!(c.slides.len(), 2, "the hidden slide is left out");
    let (a, b) = (&c.slides[0], &c.slides[1]);
    assert_eq!(a.objects.len(), 1, "no master shapes on this one");
    assert!(matches!(a.objects[0].kind, ObjKind::Picture { fit: Fit::Fill, .. }));
    assert_eq!(a.transition, Transition { kind: TransitionKind::Cover, ms: 1000, dir: Dir::Left });
    assert_eq!(b.notes, "Pray first");
    assert_eq!(b.transition, Transition::default(), "no transition in the file: the normal crossfade");
    assert_eq!((a.advance_ms, b.advance_ms), (None, None), "no \"After\" time: waits for Next");
}

#[test]
fn a_slides_after_time_turns_it_by_itself() {
    // PowerPoint's "After 5 seconds" (with clicking off), as newer PowerPoint writes it: in mc:Choice and mc:Fallback.
    let timed = format!(r#"<?xml version="1.0"?><p:sld {NS} xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" xmlns:p14="http://schemas.microsoft.com/office/powerpoint/2010/main"><p:cSld><p:spTree/></p:cSld><mc:AlternateContent><mc:Choice Requires="p14"><p:transition spd="slow" p14:dur="2000" advClick="0" advTm="5000"><p:fade/></p:transition></mc:Choice><mc:Fallback><p:transition spd="slow" advClick="0" advTm="5000"><p:fade/></p:transition></mc:Fallback></mc:AlternateContent></p:sld>"#);
    let only_time = format!(r#"<?xml version="1.0"?><p:sld {NS}><p:cSld><p:spTree/></p:cSld><p:transition advTm="2500"/></p:sld>"#);
    let file = pptx_with(&[(slide_xml("", ""), vec![]), (timed, vec![]), (only_time, vec![])], &[0, 1, 2], (12_192_000, 6_858_000), vec![]);
    let (c, _) = run(file);
    let times: Vec<Option<u32>> = c.slides.iter().map(|d| d.advance_ms).collect();
    assert_eq!(times, [None, Some(5000), Some(2500)]);
    assert_eq!(c.slides[1].transition, Transition { kind: TransitionKind::Fade, ms: 2000, dir: Dir::default() });
    assert_eq!(c.slides[2].transition, Transition::default(), "a time with no effect keeps the normal crossfade");
    // The room's slides: the timed slide turns by itself, the others wait for Next.
    let shown: Vec<Option<u32>> = crate::slides::design_slides(&c.slides).iter().map(|s| s.advance_ms).collect();
    assert_eq!(shown, [None, Some(5000), Some(2500)]);
}

#[test]
fn after_times_are_left_out_when_use_timings_is_off() {
    let timed = format!(r#"<?xml version="1.0"?><p:sld {NS}><p:cSld><p:spTree/></p:cSld><p:transition advTm="2500"><p:fade/></p:transition></p:sld>"#);
    let (name, xml) = crate::import::transitions::tests::pres_props(r#" useTimings="0""#);
    let file = pptx_with(&[(timed, vec![])], &[0], (12_192_000, 6_858_000), vec![(name, xml.into_bytes())]);
    let (c, _) = run(file);
    assert_eq!(c.slides[0].advance_ms, None, "PowerPoint's show waits for clicks");
    assert_eq!(c.slides[0].transition.kind, TransitionKind::Fade, "the transition stays");
}

/// One effect as PowerPoint writes it, inside its click group.
fn effect(ctn_id: u32, spid: u32, node: &str, class: &str, preset: u32, sub: u32, delay: u32, behaviour: &str) -> String {
    let outer_delay = if node == "clickEffect" { "indefinite" } else { "0" };
    format!(r#"<p:par><p:cTn id="{}" fill="hold"><p:stCondLst><p:cond delay="{outer_delay}"/></p:stCondLst><p:childTnLst><p:par><p:cTn id="{}" fill="hold"><p:stCondLst><p:cond delay="0"/></p:stCondLst><p:childTnLst>
<p:par><p:cTn id="{ctn_id}" presetID="{preset}" presetClass="{class}" presetSubtype="{sub}" fill="hold" nodeType="{node}"><p:stCondLst><p:cond delay="{delay}"/></p:stCondLst><p:childTnLst>
<p:set><p:cBhvr><p:cTn id="{}" dur="1" fill="hold"><p:stCondLst><p:cond delay="0"/></p:stCondLst></p:cTn><p:tgtEl><p:spTgt spid="{spid}"/></p:tgtEl><p:attrNameLst><p:attrName>style.visibility</p:attrName></p:attrNameLst></p:cBhvr><p:to><p:strVal val="visible"/></p:to></p:set>
{behaviour}</p:childTnLst></p:cTn></p:par></p:childTnLst></p:cTn></p:par></p:childTnLst></p:cTn></p:par>"#, ctn_id + 100, ctn_id + 200, ctn_id + 300)
}

fn behave(spid: u32, dur: u32, extra: &str) -> String {
    format!(r#"<p:animEffect transition="in" filter="fade"><p:cBhvr><p:cTn id="999" dur="{dur}"/><p:tgtEl><p:spTgt spid="{spid}"/></p:tgtEl></p:cBhvr></p:animEffect>{extra}"#)
}

#[test]
fn animations_become_steps_on_the_objects_made() {
    let shapes = (2..=8).map(|i| sp(i, &format!("S{i}"), "", &(xf(0, 0, 1_219_200, 685_800) + r#"<a:prstGeom prst="rect"/><a:solidFill><a:srgbClr val="333333"/></a:solidFill>"#), "")).collect::<String>();
    let oval = sp(9, "Oval", "", &(xf(0, 0, 1_219_200, 685_800) + r#"<a:prstGeom prst="ellipse"/><a:solidFill><a:srgbClr val="333333"/></a:solidFill>"#), r#"<a:p><a:r><a:t>Hi</a:t></a:r></a:p>"#);
    let steps = [
        effect(5, 2, "clickEffect", "entr", 10, 0, 0, &behave(2, 750, "")),
        effect(10, 3, "withEffect", "entr", 2, 8, 250, &behave(3, 500, "")),
        effect(15, 4, "afterEffect", "emph", 8, 0, 0, r#"<p:animRot by="-10800000"><p:cBhvr><p:cTn id="998" dur="2000"/><p:tgtEl><p:spTgt spid="4"/></p:tgtEl></p:cBhvr></p:animRot>"#),
        effect(20, 5, "clickEffect", "exit", 22, 4, 0, &behave(5, 500, "")),
        effect(25, 6, "clickEffect", "path", 0, 0, 0, r#"<p:animMotion origin="layout" path="M 0 0 L 0.25 0.1 E" pathEditMode="relative"><p:cBhvr><p:cTn id="997" dur="2000"/><p:tgtEl><p:spTgt spid="6"/></p:tgtEl></p:cBhvr></p:animMotion>"#),
        effect(30, 7, "clickEffect", "entr", 37, 0, 0, &behave(7, 1000, "")),
        effect(35, 8, "withEffect", "entr", 1, 0, 0, ""),
        effect(40, 9, "clickEffect", "emph", 6, 0, 0, r#"<p:animScale><p:cBhvr><p:cTn id="996" dur="1000"/><p:tgtEl><p:spTgt spid="9"/></p:tgtEl></p:cBhvr><p:by x="200000" y="200000"/></p:animScale>"#),
    ].concat();
    let timing = format!(r#"<p:timing><p:tnLst><p:par><p:cTn id="1" dur="indefinite" restart="never" nodeType="tmRoot"><p:childTnLst><p:seq concurrent="1" nextAc="seek"><p:cTn id="2" dur="indefinite" nodeType="mainSeq"><p:childTnLst>{steps}</p:childTnLst></p:cTn><p:prevCondLst/><p:nextCondLst/></p:seq></p:childTnLst></p:cTn></p:par></p:tnLst></p:timing>"#);
    let (c, _) = run(pptx(&[(slide_xml(&(shapes + &oval), &timing), vec![])], &[0], (12_192_000, 6_858_000)));
    let d = &c.slides[0];
    let id = |name_index: usize| d.objects[2 + name_index].id;
    let a = &d.anims;
    assert_eq!(a.len(), 9, "{a:#?}");
    let row = |x: &Anim| (x.kind, x.effect, x.start, x.delay_ms, x.dur_ms, x.dir);
    assert_eq!((a[0].obj, row(&a[0])), (id(0), (AnimKind::Entrance, Effect::Fade, Start::OnClick, 0, 750, None)));
    assert_eq!((a[1].obj, row(&a[1])), (id(1), (AnimKind::Entrance, Effect::Fly, Start::WithPrevious, 250, 500, Some(Dir::Left))));
    assert_eq!((row(&a[2]), a[2].amount), ((AnimKind::Emphasis, Effect::Spin, Start::AfterPrevious, 0, 2000, None), Some(-180.0)));
    assert_eq!(row(&a[3]), (AnimKind::Exit, Effect::Wipe, Start::OnClick, 0, 500, Some(Dir::Down)));
    assert_eq!(row(&a[4]).0, AnimKind::Motion);
    let moved = a[4].path.as_ref().unwrap().moved();
    assert!(near(moved.0, 25.0) && near(moved.1, 10.0), "{moved:?}");
    assert_eq!(row(&a[5]), (AnimKind::Entrance, Effect::Fade, Start::OnClick, 0, 1000, None), "a preset we don't have fades");
    assert_eq!(row(&a[6]), (AnimKind::Entrance, Effect::Appear, Start::WithPrevious, 0, 0, None));
    // The oval made a shape and its words: both grow, together.
    assert_eq!((a[7].obj, a[8].obj, a[7].effect, a[7].amount, a[8].start), (id(7), id(8), Effect::Grow, Some(200.0), Start::WithPrevious));
    assert_eq!(d.steps(), 5);
}

#[test]
fn powerpoint_preset_table() {
    let cv_preset = |class: &str, id: u32, sub: u32| {
        let doc = Document::parse("<x/>").unwrap();
        let geo = Geo { s: 1.0, ox: 0.0, oy: 0.0, cx: W, cy: H };
        let cv = Conv { geo: &geo, major: String::new(), minor: String::new(), title: vec![], body: vec![], other: vec![], deflt: vec![], layout: None, master: None, colors: Colors::from_theme(None), table_styles: HashMap::new() };
        cv.preset(doc.root_element(), class, id, sub).map(|a| (a.kind, a.effect, a.dir))
    };
    use AnimKind::*;
    let e = |id, sub| cv_preset("entr", id, sub).map(|(_, e, d)| (e, d));
    assert_eq!(e(1, 0), Some((Effect::Appear, None)));
    assert_eq!(e(10, 0), Some((Effect::Fade, None)));
    assert_eq!(e(2, 4), Some((Effect::Fly, Some(Dir::Down))));
    assert_eq!(e(2, 1), Some((Effect::Fly, Some(Dir::Up))));
    assert_eq!(e(2, 8), Some((Effect::Fly, Some(Dir::Left))));
    assert_eq!(e(2, 2), Some((Effect::Fly, Some(Dir::Right))));
    assert_eq!(e(22, 8), Some((Effect::Wipe, Some(Dir::Left))));
    assert_eq!(e(16, 21), Some((Effect::Split, None)));
    assert_eq!(e(53, 16), Some((Effect::Zoom, None)));
    assert_eq!(e(23, 16), Some((Effect::Zoom, None)));
    assert_eq!(e(42, 0), Some((Effect::Float, None)));
    assert_eq!(e(47, 0), Some((Effect::Float, Some(Dir::Up))));
    assert_eq!(e(26, 0), Some((Effect::Fade, None)), "Bounce: fades");
    assert_eq!(cv_preset("exit", 10, 0), Some((Exit, Effect::Fade, None)));
    assert_eq!(cv_preset("emph", 8, 0), Some((Emphasis, Effect::Spin, None)));
    assert_eq!(cv_preset("emph", 6, 0), Some((Emphasis, Effect::Grow, None)));
    assert_eq!(cv_preset("emph", 26, 0), Some((Emphasis, Effect::Pulse, None)));
    assert_eq!(cv_preset("emph", 32, 0), Some((Emphasis, Effect::Pulse, None)), "Teeter pulses");
    assert_eq!(cv_preset("path", 1, 0), None, "a path with no path is left out");
    assert_eq!(cv_preset("verb", 1, 0), None);
}

#[test]
fn not_a_presentation_reads_as_none() {
    let mut put = |_: &[u8], _: &str| None;
    assert!(convert(Cursor::new(b"nope".to_vec()), &mut put).is_none());
}

#[tokio::test]
async fn the_job_puts_the_slides_in_the_service_and_says_what_was_lost() {
    use crate::app::{test_app, ImportPurpose, Imported};
    let app = test_app();
    let heart = sp(9, "Heart", "", &(xf(0, 0, 1_219_200, 1_219_200) + r#"<a:prstGeom prst="heart"/><a:solidFill><a:srgbClr val="FF00FF"/></a:solidFill>"#), "");
    let dir = std::env::temp_dir().join(format!("v11-pptx-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("Welcome.pptx");
    std::fs::write(&file, pptx(&[(slide_xml(&heart, ""), vec![])], &[0], (12_192_000, 6_858_000))).unwrap();
    let Imported::Job(job) = app.import_path(&file, ImportPurpose::Slides, |_| {}).await.unwrap() else { panic!("no job") };
    let began = std::time::Instant::now();
    while !app.job_ends.lock().unwrap().iter().any(|(j, _)| *j == job) {
        assert!(began.elapsed() < std::time::Duration::from_secs(20), "timed out");
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
    let made = app.job_ends.lock().unwrap().iter().find(|(j, _)| *j == job).unwrap().1.expect("made an item");
    let d = app.data().clone();
    let item = d.service().unwrap().items.iter().find(|i| i.id == made).unwrap().clone();
    let ItemKind::Design { title, slides } = item.kind else { panic!() };
    assert_eq!((title.as_str(), slides.len(), slides[0].objects.len()), ("Welcome", 1, 3));
    assert!(slides[0].assets().iter().all(|a| app.store.asset_path(a).exists()), "the logo is in the store");
    let card = app.jobs.lock().unwrap().iter().find(|j| j.id == job).cloned().expect("the card stays for its note");
    assert_eq!(card.note.as_deref(), Some(lost_note(1).as_str()));
    assert_eq!(lost_note(1), "1 object couldn't be converted; use Pictures for an exact look.");
}

#[tokio::test]
async fn an_odp_file_comes_in_through_the_same_job() {
    use crate::app::{test_app, ImportPurpose, Imported};
    let app = test_app();
    let content = r#"<?xml version="1.0" encoding="UTF-8"?><office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:presentation="urn:oasis:names:tc:opendocument:xmlns:presentation:1.0"><office:body><office:presentation><draw:page draw:name="1"/><draw:page draw:name="2"/></office:presentation></office:body></office:document-content>"#;
    let file = std::env::temp_dir().join(format!("v11-pptx-{}.odp", Uuid::new_v4()));
    std::fs::write(&file, zip_of(&[("mimetype".into(), b"application/vnd.oasis.opendocument.presentation".to_vec()), ("content.xml".into(), content.as_bytes().to_vec())])).unwrap();
    let Imported::Job(job) = app.import_path(&file, ImportPurpose::Slides, |_| {}).await.unwrap() else { panic!("no job") };
    let began = std::time::Instant::now();
    while !app.job_ends.lock().unwrap().iter().any(|(j, _)| *j == job) {
        assert!(began.elapsed() < std::time::Duration::from_secs(20), "timed out");
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
    let made = app.job_ends.lock().unwrap().iter().find(|(j, _)| *j == job).unwrap().1.expect("made an item");
    let d = app.data().clone();
    let item = d.service().unwrap().items.iter().find(|i| i.id == made).unwrap().clone();
    assert!(matches!(item.kind, ItemKind::Design { ref slides, .. } if slides.len() == 2), "{:?}", item.kind);
}

#[test]
fn words_keep_their_own_looks_spacing_and_line_breaks() {
    let body = r#"<a:p><a:pPr algn="ctr"><a:lnSpc><a:spcPct val="150000"/></a:lnSpc><a:spcAft><a:spcPts val="1200"/></a:spcAft></a:pPr><a:r><a:rPr lang="en-US" sz="3200" b="1"><a:solidFill><a:srgbClr val="FFC000"/></a:solidFill></a:rPr><a:t>Amazing</a:t></a:r><a:r><a:rPr lang="en-US" sz="3200" i="1" u="sng"/><a:t> grace</a:t></a:r><a:br><a:rPr lang="en-US" sz="3200"/></a:br><a:r><a:rPr lang="en-US" sz="3200" strike="sngStrike"/><a:t>how sweet the sound</a:t></a:r></a:p>
<a:p><a:pPr algn="r"><a:spcBef><a:spcPct val="50000"/></a:spcBef><a:buFont typeface="Arial"/><a:buChar char="&#8226;"/></a:pPr><a:r><a:rPr lang="en-US" sz="3200"/><a:t>that saved a wretch like me</a:t></a:r></a:p>"#;
    let tb = sp(4, "TextBox 3", "", &(xf(0, 0, 6_096_000, 3_429_000) + r#"<a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/>"#), body);
    let (c, _) = run(pptx(&[(slide_xml(&tb, ""), vec![])], &[0], (12_192_000, 6_858_000)));
    let o = c.slides[0].objects.iter().find(|o| matches!(o.kind, ObjKind::Text { .. })).unwrap();
    let ObjKind::Text { text, style, paras } = &o.kind else { unreachable!() };
    // The break makes a line of its own; the bullet is the paragraph's mark.
    assert_eq!(text, "Amazing grace\nhow sweet the sound\n• that saved a wretch like me");
    assert_eq!(paras.len(), 3);
    // The box takes the look of most words (plain black 32 pt); the runs keep what differs.
    assert_eq!((style.size, style.color.as_str(), style.bold, style.underline, style.align), (64.0, "#000000", false, false, HAlign::Center));
    assert_eq!(paras[0].runs[0], Run { text: "Amazing".into(), color: Some("#ffc000".into()), bold: Some(true), ..Run::default() });
    assert_eq!(paras[0].runs[1], Run { text: " grace".into(), italic: Some(true), underline: Some(true), ..Run::default() });
    assert_eq!(paras[1].runs[0], Run { text: "how sweet the sound".into(), strike: Some(true), ..Run::default() });
    // 150 % lines on both lines of the first paragraph; 12 pt after it (24 px), after its last line only.
    assert_eq!((paras[0].line, paras[1].line, paras[0].after, paras[1].after), (Some(1.5), Some(1.5), 0.0, 24.0));
    // Half a line (of 32 pt) before the last; it is right-aligned and marked.
    assert_eq!((paras[2].before, paras[2].align, paras[2].bullet.as_str()), (32.0, Some(HAlign::Right), "•"));
    // Old files: one style, no paragraphs; this survives a save.
    let json = serde_json::to_string(&c.slides[0]).unwrap();
    assert_eq!(serde_json::from_str::<Design>(&json).unwrap(), c.slides[0]);
}

#[test]
fn a_paragraph_build_animates_each_paragraph() {
    let body = r#"<a:p><a:r><a:t>Welcome</a:t></a:r></a:p><a:p><a:pPr><a:buChar char="&#8226;"/></a:pPr><a:r><a:t>Coffee</a:t></a:r></a:p><a:p><a:pPr><a:buChar char="&#8226;"/></a:pPr><a:r><a:t>Prayer</a:t></a:r><a:br/><a:r><a:t>at ten</a:t></a:r></a:p>"#;
    let tb = sp(4, "TextBox 3", "", &(xf(0, 0, 6_096_000, 3_429_000) + r#"<a:prstGeom prst="rect"/><a:noFill/>"#), body);
    let by_para = |n: u32| format!(r#"<p:spTgt spid="4"><p:txEl><p:pRg st="{n}" end="{n}"/></p:txEl></p:spTgt>"#);
    let steps = [
        effect(5, 4, "clickEffect", "entr", 10, 0, 0, &behave(4, 500, "")).replace(r#"<p:spTgt spid="4"/>"#, &by_para(1)),
        effect(10, 4, "clickEffect", "entr", 10, 0, 0, &behave(4, 500, "")).replace(r#"<p:spTgt spid="4"/>"#, &by_para(2)),
    ].concat();
    let timing = format!(r#"<p:timing><p:tnLst><p:par><p:cTn id="1" dur="indefinite" nodeType="tmRoot"><p:childTnLst><p:seq concurrent="1"><p:cTn id="2" dur="indefinite" nodeType="mainSeq"><p:childTnLst>{steps}</p:childTnLst></p:cTn></p:seq></p:childTnLst></p:cTn></p:par></p:tnLst><p:bldLst><p:bldP spid="4" grpId="0" build="p"/></p:bldLst></p:timing>"#);
    let (c, _) = run(pptx(&[(slide_xml(&tb, &timing), vec![])], &[0], (12_192_000, 6_858_000)));
    let d = &c.slides[0];
    let text_id = d.objects.iter().find(|o| matches!(o.kind, ObjKind::Text { .. })).unwrap().id;
    assert_eq!(d.anims.iter().map(|a| (a.obj, a.para)).collect::<Vec<_>>(), [(text_id, Some((1, 1))), (text_id, Some((2, 3)))], "the line break made two of ours");
    assert_eq!(d.steps(), 2);
    // Shown: the first paragraph, then one more each click.
    let shown = |step: u16| d.at_step(step).objects.iter().filter_map(|o| match &o.kind {
        ObjKind::Text { paras, .. } => Some(paras.iter().filter(|p| !p.hidden).map(|p| p.words()).collect::<Vec<_>>().join("|")),
        _ => None,
    }).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("|");
    assert_eq!(shown(0), "Welcome");
    assert_eq!(shown(1), "Welcome|Coffee");
    assert_eq!(shown(2), "Welcome|Coffee|Prayer|at ten");
}

/// A graphic frame holding `data` at the bottom right quarter.
fn frame(id: u32, name: &str, data: &str) -> String {
    format!(r#"<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id="{id}" name="{name}"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x="6096000" y="3429000"/><a:ext cx="6096000" cy="3429000"/></p:xfrm><a:graphic>{data}</a:graphic></p:graphicFrame>"#)
}

#[test]
fn tables_keep_their_grid_words_fills_and_borders() {
    let cell = |t: &str, extra: &str, pr: &str| format!(r#"<a:tc{extra}><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr lang="en-US" sz="2000"/><a:t>{t}</a:t></a:r></a:p></a:txBody><a:tcPr anchor="ctr">{pr}</a:tcPr></a:tc>"#);
    let border = r#"<a:lnB w="25400"><a:solidFill><a:srgbClr val="FF0000"/></a:solidFill></a:lnB>"#;
    let tbl = format!(r#"<a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table"><a:tbl><a:tblPr firstRow="1" bandRow="1"><a:tableStyleId>{{5C22544A-7EE6-4342-B048-85BDC9FD1C3A}}</a:tableStyleId></a:tblPr><a:tblGrid><a:gridCol w="2032000"/><a:gridCol w="4064000"/></a:tblGrid>
<a:tr h="370840">{}{}</a:tr><a:tr h="740000">{}{}</a:tr><a:tr h="370840">{}{}</a:tr></a:tbl></a:graphicData>"#,
        cell("Time", "", ""), cell("Event", "", ""),
        cell("9am", "", &format!(r#"{border}<a:solidFill><a:srgbClr val="00FF00"/></a:solidFill>"#)), cell("Prayer", "", ""),
        cell("Both", r#" gridSpan="2""#, ""), cell("", r#" hMerge="1""#, ""));
    let (c, _) = run(pptx(&[(slide_xml(&frame(20, "Table 19", &tbl), ""), vec![])], &[0], (12_192_000, 6_858_000)));
    assert_eq!(c.lost, 0);
    let o = c.slides[0].objects.last().unwrap();
    let ObjKind::Table { table } = &o.kind else { panic!("{:?}", o.kind) };
    assert_eq!((table.cols.as_slice(), table.rows.as_slice()), (&[2_032_000.0, 4_064_000.0][..], &[370_840.0, 740_000.0, 370_840.0][..]));
    assert_eq!(table.text(), "Time\tEvent\n9am\tPrayer\nBoth\t");
    // Most cells: 20 pt black on the body rows; the header row is white and bold (PowerPoint's default design).
    assert_eq!((table.style.size, table.style.color.as_str(), table.style.bold), (40.0, "#000000", false));
    assert_eq!(table.cells[0].paras[0].runs[0], Run { text: "Time".into(), color: Some("#ffffff".into()), bold: Some(true), ..Run::default() });
    assert_eq!(table.cells[0].fill.as_deref(), Some("#4472c4"));
    // A cell's own fill and bottom border win; banded rows take the style's tints.
    assert_eq!(table.cells[2].fill.as_deref(), Some("#00ff00"));
    assert_eq!(table.cells[2].borders[3], Some(Outline { color: "#ff0000".into(), width: 4.0 }));
    assert_eq!(table.cells[2].borders[0].as_ref().map(|b| b.color.as_str()), Some("#ffffff"));
    assert_ne!(table.cells[3].fill, table.cells[5].fill, "banded");
    assert_eq!(table.cells[2].valign, Some(VAlign::Middle));
    assert_eq!((table.cells[4].span_cols, table.cells[5].merged), (2, true));
    assert_eq!(c.slides[0].words(), "Time  Event\n9am  Prayer\nBoth");
}

#[test]
fn charts_use_their_stored_picture_and_smartart_its_drawing() {
    let chart = frame(30, "Chart 29", r#"<a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" r:id="rId5"/></a:graphicData>"#);
    let emf_chart = frame(31, "Chart 30", r#"<a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/chart"><c:chart xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" r:id="rId6"/></a:graphicData>"#);
    let smart = frame(32, "Diagram 31", r#"<a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/diagram"><dgm:relIds xmlns:dgm="http://schemas.openxmlformats.org/drawingml/2006/diagram" r:dm="rId7" r:lo="rId8" r:qs="rId9" r:cs="rId10"/></a:graphicData>"#);
    // An ink drawing kept as a picture for older PowerPoints.
    let alt = format!(r#"<mc:AlternateContent xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006"><mc:Choice xmlns:p14="http://schemas.microsoft.com/office/powerpoint/2010/main" Requires="p14"><p:contentPart r:id="rId12"/></mc:Choice><mc:Fallback><p:pic><p:nvPicPr><p:cNvPr id="33" name="Ink 32"/><p:cNvPicPr/><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="rId2"/></p:blipFill><p:spPr><a:xfrm flipH="1"><a:off x="0" y="0"/><a:ext cx="1219200" cy="1219200"/></a:xfrm></p:spPr></p:pic></mc:Fallback></mc:AlternateContent>"#);
    let data = r#"<dgm:dataModel xmlns:dgm="http://schemas.openxmlformats.org/drawingml/2006/diagram" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><dgm:ptLst/><dgm:extLst><a:ext uri="http://schemas.microsoft.com/office/drawing/2008/diagram"><dsp:dataModelExt xmlns:dsp="http://schemas.microsoft.com/office/drawing/2008/diagram" relId="rId11" minVer="http://schemas.openxmlformats.org/drawingml/2006/diagram"/></a:ext></dgm:extLst></dgm:dataModel>"#;
    let dsp_sp = |id: u32, x: i64, text: &str| format!(r#"<dsp:sp modelId="{{{id}}}"><dsp:nvSpPr><dsp:cNvPr id="0" name=""/><dsp:cNvSpPr/></dsp:nvSpPr><dsp:spPr><a:xfrm><a:off x="{x}" y="0"/><a:ext cx="3048000" cy="1714500"/></a:xfrm><a:prstGeom prst="roundRect"><a:avLst/></a:prstGeom><a:solidFill><a:schemeClr val="accent1"/></a:solidFill></dsp:spPr><dsp:style><a:lnRef idx="0"><a:scrgbClr r="0" g="0" b="0"/></a:lnRef><a:fillRef idx="1"><a:scrgbClr r="0" g="0" b="0"/></a:fillRef><a:effectRef idx="0"><a:scrgbClr r="0" g="0" b="0"/></a:effectRef><a:fontRef idx="minor"><a:schemeClr val="lt1"/></a:fontRef></dsp:style><dsp:txBody><a:bodyPr anchor="ctr"/><a:lstStyle/><a:p><a:pPr algn="ctr"/><a:r><a:rPr lang="en-US" sz="2400"/><a:t>{text}</a:t></a:r></a:p></dsp:txBody><dsp:txXfrm><a:off x="{x}" y="0"/><a:ext cx="3048000" cy="1714500"/></dsp:txXfrm></dsp:sp>"#);
    let drawing = format!(r#"<dsp:drawing xmlns:dsp="http://schemas.microsoft.com/office/drawing/2008/diagram" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><dsp:spTree><dsp:nvGrpSpPr><dsp:cNvPr id="0" name=""/><dsp:cNvGrpSpPr/></dsp:nvGrpSpPr><dsp:grpSpPr/>{}{}</dsp:spTree></dsp:drawing>"#, dsp_sp(1, 0, "Worship"), dsp_sp(2, 3_048_000, "Word"));
    let slide = slide_xml(&[chart, emf_chart, smart, alt].concat(), "");
    let rels_list = vec![("rId2", "image", "../media/photo.png"), ("rId5", "chart", "../charts/chart1.xml"), ("rId6", "chart", "../charts/chart2.xml"), ("rId7", "diagramData", "../diagrams/data1.xml"), ("rId11", "diagramDrawing", "../diagrams/drawing1.xml")];
    let more = vec![
        ("ppt/charts/chart1.xml".to_string(), br#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"/>"#.to_vec()),
        ("ppt/charts/_rels/chart1.xml.rels".to_string(), rels(&[("rId1", "image", "../media/chart1.png")]).into_bytes()),
        ("ppt/media/chart1.png".to_string(), png(8, 4)),
        ("ppt/charts/chart2.xml".to_string(), br#"<c:chartSpace xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart"/>"#.to_vec()),
        ("ppt/charts/_rels/chart2.xml.rels".to_string(), rels(&[("rId1", "image", "../media/old.emf")]).into_bytes()),
        ("ppt/diagrams/data1.xml".to_string(), data.as_bytes().to_vec()),
        ("ppt/diagrams/drawing1.xml".to_string(), drawing.into_bytes()),
    ];
    let (c, stored) = run(pptx_with(&[(slide, rels_list)], &[0], (12_192_000, 6_858_000), more));
    let objs = &c.slides[0].objects[2..];
    // The chart's picture where the chart was.
    let ObjKind::Picture { asset, .. } = &objs[0].kind else { panic!("{:?}", objs[0].kind) };
    assert_eq!(image::load_from_memory(&stored.iter().find(|(a, _)| a == asset).unwrap().1).unwrap().width(), 8);
    assert!(near(objs[0].rect.x, 50.0) && near(objs[0].rect.w, 50.0));
    // Only an EMF picture: still a grey box.
    assert!(matches!(&objs[1].kind, ObjKind::Text { text, .. } if text == "Chart 30") && objs[1].look.fill.as_deref() == Some("#4b5563"));
    // The SmartArt's two boxes with their words, placed in the frame.
    let words: Vec<(&str, f32)> = objs.iter().filter_map(|o| match &o.kind { ObjKind::Text { text, .. } if o.look.fill.as_deref() == Some("#4472c4") => Some((text.as_str(), o.rect.x)), _ => None }).collect();
    assert_eq!(words.len(), 2, "{objs:#?}");
    assert_eq!(words[0].0, "Worship");
    assert!(near(words[0].1, 50.0) && near(words[1].1, 75.0), "{words:?}");
    // The ink's stored picture, mirrored.
    let ink = objs.last().unwrap();
    assert!(matches!(ink.kind, ObjKind::Picture { .. }) && ink.flip_h && !ink.flip_v);
    assert_eq!(c.lost, 1);
}

#[test]
fn flipped_shapes_are_mirrored_and_words_stay_readable() {
    let shapes = [
        sp(5, "Tri", "", r#"<a:xfrm flipV="1"><a:off x="0" y="0"/><a:ext cx="1219200" cy="1219200"/></a:xfrm><a:prstGeom prst="triangle"/><a:solidFill><a:srgbClr val="FFFFFF"/></a:solidFill>"#, ""),
        sp(6, "Arrow", "", r#"<a:xfrm flipH="1"><a:off x="0" y="0"/><a:ext cx="1219200" cy="609600"/></a:xfrm><a:prstGeom prst="rightArrow"/><a:solidFill><a:srgbClr val="FFFFFF"/></a:solidFill>"#, ""),
        sp(7, "Words", "", r#"<a:xfrm flipH="1"><a:off x="0" y="0"/><a:ext cx="1219200" cy="609600"/></a:xfrm><a:prstGeom prst="rect"/>"#, r#"<a:p><a:r><a:t>Read me</a:t></a:r></a:p>"#),
    ].concat();
    let (c, _) = run(pptx(&[(slide_xml(&shapes, ""), vec![])], &[0], (12_192_000, 6_858_000)));
    let o = &c.slides[0].objects[2..];
    assert!(matches!(o[0].kind, ObjKind::Shape { shape: Shape::Triangle }) && o[0].flip_v && !o[0].flip_h && o[0].rotation == 0.0, "upside down by a mirror, not a turn");
    assert!(matches!(o[1].kind, ObjKind::Shape { shape: Shape::Arrow }) && o[1].flip_h, "points left");
    assert!(matches!(o[2].kind, ObjKind::Text { .. }) && !o[2].flip_h);
}

#[test]
fn charts_made_by_real_powerpoint_are_drawn() {
    // `tests/fixtures/import/powerpoint-charts.pptx`: saved by PowerPoint (Microsoft 365, November 2026) with its
    // sample column, line and pie charts, one a slide. None keeps a picture of itself.
    let file = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/import/powerpoint-charts.pptx")).unwrap();
    let (c, _) = run(file);
    assert_eq!((c.slides.len(), c.lost), (3, 0), "a chart came over as a grey box");
    let words = |d: &Design| -> Vec<String> { d.objects.iter().filter_map(|o| match &o.kind { ObjKind::Text { text, .. } => Some(text.clone()), _ => None }).collect() };
    let bars = |d: &Design| d.objects.iter().filter(|o| matches!(o.kind, ObjKind::Shape { shape: Shape::Rect }) && ["#4472c4", "#ed7d31", "#a5a5a5", "#ffc000"].contains(&o.look.fill.as_deref().unwrap_or(""))).count();
    // Columns: 4 categories of 3 series.
    let w = words(&c.slides[0]);
    assert_eq!(bars(&c.slides[0]), 12, "{w:?}");
    for want in ["Chart 1", "Category 1", "Category 4", "4.3", "■ Series 1   ■ Series 2   ■ Series 3"] { assert!(w.iter().any(|t| t == want), "{want}: {w:?}") }
    // Lines: one drawn line a series, four points each.
    let lines: Vec<usize> = c.slides[1].objects.iter().filter_map(|o| match &o.kind { ObjKind::Path { points, .. } => Some(points.len()), _ => None }).collect();
    assert_eq!(lines, [4, 4, 4]);
    // Pie: four shares, named with their percentages.
    let w = words(&c.slides[2]);
    assert_eq!(bars(&c.slides[2]), 4, "{w:?}");
    assert!(w.iter().any(|t| t.starts_with("■ 1st Qtr 58.6%")), "{w:?}");
}

/// A picture on the master shows on every slide, but is read from the file and put in the store once: repeats used
/// up the import's budget, and the later slides of a big deck then lost their layout.
#[test]
fn a_masters_picture_is_read_and_stored_once() {
    let slides: Vec<(String, Vec<(&str, &str, &str)>)> = (0..3).map(|_| (slide_xml("", ""), vec![])).collect();
    let (c, stored) = run(pptx(&slides, &[0, 1, 2], (12_192_000, 6_858_000)));
    assert_eq!(stored.len(), 1, "the logo once");
    assert_eq!(c.slides.len(), 3);
    for d in &c.slides {
        assert!(d.objects.iter().any(|o| matches!(&o.kind, ObjKind::Picture { asset, .. } if asset == &stored[0].0)), "every slide shows the logo");
    }
}

/// An editable slide set holds MAX_SLIDES; the rest are counted for the job's note, and nothing of theirs is stored.
#[test]
fn slides_past_the_limit_are_counted_not_converted() {
    let n = MAX_SLIDES + 3;
    let slides: Vec<(String, Vec<(&str, &str, &str)>)> = (0..n).map(|_| (slide_xml("", ""), vec![])).collect();
    let order: Vec<usize> = (0..n).collect();
    let (c, _) = run(pptx(&slides, &order, (12_192_000, 6_858_000)));
    assert_eq!((c.slides.len(), c.left_out), (MAX_SLIDES, 3));
}

#[test]
fn the_job_note_says_both_what_was_left_out_and_what_was_lost() {
    assert_eq!(notes_of(0, None), None);
    assert_eq!(notes_of(0, Some("lost".into())), Some("lost".into()));
    assert_eq!(notes_of(3, None), Some(left_out_note(MAX_SLIDES + 3)));
    assert_eq!(notes_of(3, Some("lost".into())), Some(format!("{} lost", left_out_note(MAX_SLIDES + 3))));
}

/// A crafted slide nested a hundred thousand levels deep comes in empty instead of overflowing the stack.
#[test]
fn deeply_nested_shapes_do_not_crash_the_import() {
    let n = 100_000;
    let deep = format!("{}{}", "<a:AlternateContent><a:Fallback>".repeat(n), "</a:Fallback></a:AlternateContent>".repeat(n));
    let (c, _) = run(pptx(&[(slide_xml(&deep, ""), vec![])], &[0], (12_192_000, 6_858_000)));
    assert_eq!(c.slides.len(), 1);
}

/// Imports `file` as editable slides and waits for its job: the item it made, or the error it ended with.
async fn import_slides(app: &std::sync::Arc<App>, file: &Path) -> Result<crate::model::ServiceItem, String> {
    use crate::app::{ImportPurpose, Imported};
    let Imported::Job(job) = app.import_path(file, ImportPurpose::Slides, |_| {}).await.unwrap() else { panic!("no job") };
    let began = std::time::Instant::now();
    loop {
        let card = app.jobs.lock().unwrap().iter().find(|j| j.id == job).cloned();
        if let Some(e) = card.as_ref().and_then(|j| j.error.clone()) { return Err(e) }
        if let Some((_, made)) = app.job_ends.lock().unwrap().iter().find(|(j, _)| *j == job).cloned() {
            let made = made.expect("made an item");
            return Ok(app.data().service().unwrap().items.iter().find(|i| i.id == made).unwrap().clone());
        }
        assert!(began.elapsed() < std::time::Duration::from_secs(60), "timed out");
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
}

#[tokio::test]
async fn keynote_files_the_reader_cannot_take_say_why() {
    let app = crate::app::test_app();
    let dir = std::env::temp_dir().join(format!("v11-key-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let write = |name: &str, entries: &[(&str, &[u8])]| {
        let file = dir.join(name);
        std::fs::write(&file, zip_of(&entries.iter().map(|(n, d)| (n.to_string(), d.to_vec())).collect::<Vec<_>>())).unwrap();
        file
    };
    use super::super::keynote::ReadError;
    let locked = write("Locked.key", &[("Index/Document.iwa", b"x"), ("Index/Slide.iwa", b"x"), (".iwph", b"hint")]);
    assert_eq!(import_slides(&app, &locked).await.unwrap_err(), ReadError::Password.message());
    // Keynote 6 keeps its objects in Index.zip, where the sniff does not look; the reader still says what it is.
    let old = write("Old.key", &[("Index.zip", b"x"), ("Metadata/Properties.plist", b"x")]);
    assert_eq!(import_slides(&app, &old).await.unwrap_err(), ReadError::TooOld.message());
    let other = write("Other.key", &[("readme.txt", b"hello")]);
    assert_eq!(import_slides(&app, &other).await.unwrap_err(), only_pptx());
    // A Keynote package is a folder, which stays where it is.
    let package = dir.join("Talk.key");
    std::fs::create_dir_all(package.join("Index")).unwrap();
    assert_eq!(import_slides(&app, &package).await.unwrap_err(), super::super::strings::keynote_package());
    assert!(package.join("Index").is_dir(), "the operator's folder is left alone");
}

/// With `RP_KEYNOTE_SAMPLES` naming a folder of real `.key` files, the smallest comes in as one item of editable
/// slides with every picture in the store. The files are private: this checks counts only, never words.
#[tokio::test]
async fn a_real_keynote_file_comes_in_through_the_same_job() {
    let Some(dir) = std::env::var_os("RP_KEYNOTE_SAMPLES") else { return };
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "key")).collect();
    files.sort_by_key(|p| std::fs::metadata(p).map(|m| m.len()).unwrap_or(u64::MAX));
    let file = files.first().expect("a .key in RP_KEYNOTE_SAMPLES");
    let app = crate::app::test_app();
    let item = import_slides(&app, file).await.unwrap();
    let ItemKind::Design { title, slides } = item.kind else { panic!("not editable slides") };
    assert_eq!(title, file.file_stem().unwrap().to_string_lossy());
    assert!(!slides.is_empty());
    assert!(slides.iter().flat_map(|s| s.assets()).all(|a| app.store.asset_path(&a).exists()), "every picture is in the store");
}
