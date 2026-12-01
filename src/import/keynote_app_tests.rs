//! Tests for the Keynote picture route. The pure parts run everywhere; the export itself runs against
//! `fake_osascript` (this test binary run again), so it is tested on every system, not only on a Mac.
use super::*;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tokio_util::sync::CancellationToken;

#[test]
fn read_said_reads_every_line_and_ignores_the_rest() {
    let said = read_said("ATTACHED\nSTARTED_BY_US\nCOUNT 12\r\nSIZE 1920 1080\nDOC /Users/a b/input.key\nnoise\n");
    assert_eq!(said, Said { attached: true, started: true, count: Some(12), size: Some((1920.0, 1080.0)), doc: Some("/Users/a b/input.key".into()), ..Said::default() });
    assert_eq!(read_said("SIZE 1024,5 768").size, Some((1024.5, 768.0)), "a decimal comma");
    assert!(read_said("EXPORTED").exported);
    assert!(read_said("CLOSED\n").closed);
    assert_eq!(read_said("ERROR -1708").error, Some(-1708));
    for junk in ["COUNT", "COUNT x", "COUNT 3 4", "SIZE 0 768", "SIZE 1024", "SIZE -1 768", "SIZE NaN 768", "SIZE 1e9 768", "DOC relative/path.key", "DOC ", "ATTACHED 1", "attached", "ERROR x"] {
        let said = read_said(junk);
        assert_eq!(said, Said::default(), "{junk:?}");
    }
}

#[test]
fn error_code_reads_the_number_at_the_end() {
    assert_eq!(error_code("12:40: execution error: Not authorized to send Apple events to Keynote. (-1743)\n"), Some(-1743));
    assert_eq!(error_code("execution error: Keynote got an error: Can’t get document 1. (-1728)"), Some(-1728));
    assert_eq!(error_code("no number here"), None);
    assert_eq!(error_code("(oops)"), None);
    assert_eq!(error_code(")("), None);
}

#[test]
fn failures_are_sorted_for_the_operator() {
    assert_eq!(failure(Some(-1743), true), Failure::NotAllowed);
    assert_eq!(failure(Some(-1744), false), Failure::NotAllowed);
    assert_eq!(failure(Some(-600), true), Failure::NotStarted);
    assert_eq!(failure(Some(-10814), false), Failure::NotStarted);
    assert_eq!(failure(None, false), Failure::NotStarted);
    assert_eq!(failure(Some(-1708), false), Failure::NotStarted);
    assert_eq!(failure(Some(-1708), true), Failure::CannotRead);
    assert_eq!(failure(None, true), Failure::CannotRead);
    assert_eq!(message(Failure::NotAllowed), keynote_not_allowed());
    assert_eq!(message(Failure::NotStarted), keynote_not_started());
    assert_eq!(message(Failure::CannotRead), keynote_cannot_read());
}

#[test]
fn script_args_keep_paths_out_of_the_script() {
    let nasty = "/tmp/a\" & (do shell script \"echo hi\") & \"b.key";
    let args = script_args(OPEN_SCRIPT, &[OsStr::new(nasty)]);
    let lines: Vec<&str> = OPEN_SCRIPT.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(args.len(), lines.len() * 2 + 1);
    for (i, line) in lines.iter().enumerate() {
        assert_eq!(args[i * 2], "-e");
        assert_eq!(args[i * 2 + 1], *line);
    }
    // The path is the run handler's argument, exactly as given, and in no script line.
    assert_eq!(args.last().unwrap(), nasty);
    assert!(!args[..args.len() - 1].iter().any(|a| a.to_string_lossy().contains("echo hi")));
    let two = script_args(CLOSE_SCRIPT, &[OsStr::new("/x.key"), OsStr::new("1")]);
    assert_eq!(&two[two.len() - 2..], ["/x.key", "1"]);
}

#[test]
fn exported_pictures_are_numbered_by_the_end_of_their_name() {
    assert_eq!(slide_number("input.001.png"), Some(1));
    assert_eq!(slide_number("input.010.PNG"), Some(10));
    assert_eq!(slide_number("My Talk 2024.012.png"), Some(12));
    assert_eq!(slide_number("Slide7.png"), Some(7));
    assert_eq!(slide_number("Lobpreis é1.png"), Some(1));
    for none in ["input.png", ".DS_Store", "._input.001.png", "input.001.jpeg", "input.001.png.tmp", "input.1234567.png", "png", "é.png", "aé"] {
        assert_eq!(slide_number(none), None, "{none:?}");
    }
}

#[test]
fn pictures_sort_by_number_not_by_name() {
    let files: Vec<PathBuf> = ["input.010.png", "input.002.png", "input.001.png", "input.100.png"].iter().map(PathBuf::from).collect();
    let ordered = in_slide_order(files).unwrap();
    let names: Vec<String> = ordered.iter().map(|p| p.display().to_string()).collect();
    assert_eq!(names, ["input.001.png", "input.002.png", "input.010.png", "input.100.png"]);
    // Two pictures for one slide, or a name without a number: the order is not known.
    assert_eq!(in_slide_order(vec!["a.001.png".into(), "sub/a.001.png".into()]), None);
    assert_eq!(in_slide_order(vec!["a.001.png".into(), "a.png".into()]), None);
    assert_eq!(in_slide_order(Vec::new()), Some(Vec::new()));
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rp-kn-{tag}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn pictures_are_found_one_folder_down_but_no_deeper() {
    let dir = temp_dir("collect");
    std::fs::write(dir.join("input.001.png"), b"x").unwrap();
    std::fs::write(dir.join(".hidden.002.png"), b"x").unwrap();
    std::fs::write(dir.join("notes.txt"), b"x").unwrap();
    std::fs::create_dir_all(dir.join("input").join("deeper")).unwrap();
    std::fs::write(dir.join("input").join("input.002.PNG"), b"x").unwrap();
    std::fs::write(dir.join("input").join("deeper").join("input.003.png"), b"x").unwrap();
    let mut found: Vec<String> = collect_pngs(&dir).unwrap().iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
    found.sort();
    assert_eq!(found, ["input.001.png", "input.002.PNG"]);
    assert!(collect_pngs(&dir.join("missing")).is_err());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn pictures_must_have_the_slide_shape() {
    assert!(fits((1920, 1080), (1920.0, 1080.0)));
    assert!(fits((3840, 2160), (1920.0, 1080.0)), "Retina pictures are twice the size");
    assert!(fits((1024, 768), (1024.0, 768.0)));
    assert!(!fits((1024, 768), (1920.0, 1080.0)));
    assert!(!fits((0, 1080), (1920.0, 1080.0)));
    assert!(!fits((MAX_SIDE + 1, 9217), (MAX_SIDE as f32 + 1.0, 9217.0)));
}

#[test]
fn keynote_is_looked_for_in_both_applications_folders() {
    assert_eq!(candidates(None), [PathBuf::from("/Applications/Keynote.app")]);
    let home = Path::new("/Users/someone");
    assert_eq!(candidates(Some(home)), [PathBuf::from("/Applications/Keynote.app"), home.join("Applications").join("Keynote.app")]);
    assert_eq!(first_app("\n/Volumes/Old/Keynote.app\n/Applications/Keynote.app\n"), Some(PathBuf::from("/Volumes/Old/Keynote.app")));
    assert_eq!(first_app("  /Applications/Keynote.app  "), Some(PathBuf::from("/Applications/Keynote.app")));
    assert_eq!(first_app(""), None);
    assert_eq!(first_app("Keynote.app\n/Applications/Keynote"), None);
}

#[test]
fn timeout_scales_with_slides_and_caps_at_600s() {
    assert_eq!(Keynote::timeout_for(0), Duration::from_secs(60));
    assert_eq!(Keynote::timeout_for(3), Duration::from_secs(90));
    assert_eq!(Keynote::timeout_for(54), Duration::from_secs(600));
    assert_eq!(Keynote::timeout_for(usize::MAX), Duration::from_secs(600));
}

/// The script lines that contain `word`.
fn lines_with<'a>(script: &'a str, word: &str) -> Vec<&'a str> {
    script.lines().filter(|l| l.contains(word)).map(str::trim).collect()
}

#[test]
fn scripts_ask_keynote_by_id_and_take_paths_only_as_arguments() {
    for (script, step) in [(OPEN_SCRIPT, "open"), (EXPORT_SCRIPT, "export"), (CLOSE_SCRIPT, "close")] {
        let mut lines = script.lines().map(str::trim).filter(|l| !l.is_empty());
        assert_eq!(lines.next(), Some(format!("-- step: {step}").as_str()));
        assert_eq!(lines.next(), Some("on run argv"));
        assert!(script.contains(&format!("application id \"{BUNDLE_ID}\"")));
        assert!(!script.contains("application \"Keynote\""));
        for banned in ["do shell script", "run script", "System Events", "kill"] {
            assert!(!script.contains(banned), "{step}: {banned}");
        }
        assert!(script.is_ascii(), "{step}");
    }
}

#[test]
fn only_the_close_script_closes_or_quits_and_only_what_is_ours() {
    for script in [OPEN_SCRIPT, EXPORT_SCRIPT] {
        assert!(lines_with(script, "quit").is_empty());
        assert!(lines_with(script, "close").is_empty());
    }
    assert_eq!(lines_with(CLOSE_SCRIPT, "quit"), ["if startedByUs and (count of documents) is 0 then quit"]);
    assert_eq!(lines_with(CLOSE_SCRIPT, "close ("), ["close (contents of d) saving no"]);
    // The close sits under the check that the document is ours.
    let check = CLOSE_SCRIPT.find("if POSIX path of (file of d) is docPath then").unwrap();
    assert!(check < CLOSE_SCRIPT.find("close (contents of d)").unwrap());
    // A Keynote that is not running is never started by the clean-up.
    let running = CLOSE_SCRIPT.find("is running) then return \"CLOSED\"").unwrap();
    assert!(running < CLOSE_SCRIPT.find("tell application id").unwrap());
    assert!(lines_with(CLOSE_SCRIPT, "startedByUs to").iter().all(|l| l.contains("(item 2 of argv) is \"1\"")));
}

#[test]
fn the_open_script_says_who_started_keynote_before_opening_the_file() {
    let was = OPEN_SCRIPT.find("set wasRunning to").unwrap();
    let tell = OPEN_SCRIPT.find("tell application id").unwrap();
    let attached = OPEN_SCRIPT.find("\"ATTACHED\"").unwrap();
    let open = OPEN_SCRIPT.find("open inputFile").unwrap();
    assert!(was < tell && tell < attached && attached < open);
    assert_eq!(lines_with(OPEN_SCRIPT, "STARTED_BY_US"), ["if (not wasRunning) and hadOpen is 0 then set end of said to \"STARTED_BY_US\""]);
    assert!(OPEN_SCRIPT.contains("every slide of doc whose skipped is false"));
    assert!(EXPORT_SCRIPT.contains("as slide images with properties {image format:PNG, skipped slides:false}"));
}

// The export against a fake osascript.

const NAME: &str = "import::keynote_app::tests::fake_osascript";
const OPEN: &str = "RP_FAKE_KN_OPEN";
const EXPORT: &str = "RP_FAKE_KN_EXPORT";
const MARK: &str = "RP_FAKE_KN_MARK";
/// The document's file as the fake Keynote names it, with a space as real names often have.
const DOC: &str = "/fake/My Talk.key";

fn now_ms() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()
}

/// Not a real test: osascript's stand-in, this test binary run again. It finds the step from the script's
/// `-- step:` line and the script's arguments after the `-e` lines, and adds `<step> <arguments>` to the file in
/// `RP_FAKE_KN_MARK`. The open run follows `RP_FAKE_KN_OPEN`, comma separated: `attached`, `started`, `count:<n>`,
/// `size:<w>:<h>`, `doc`, `error:<n>` (each prints its line), `refused:<n>` (fails as osascript does, before
/// Keynote answers), `sleep:<ms>`, `hang`. The export run follows `RP_FAKE_KN_EXPORT`: `pngs:<n>:<w>:<h>`
/// (writes `input.NNN.png` into its folder, last first, slide i red i×10), `exported`, `error:<n>`, `sleep:<ms>`,
/// `hang`, and adds `start <ms>` and `end <ms>`. The close run prints `CLOSED`. Like osascript, the result is
/// printed when the run ends.
#[test]
fn fake_osascript() {
    use std::io::Write;
    let Ok(mark) = std::env::var(MARK) else { return };
    let log = |line: String| writeln!(std::fs::OpenOptions::new().create(true).append(true).open(&mark).unwrap(), "{line}").unwrap();
    let args: Vec<String> = std::env::args().collect();
    let mut i = args.iter().position(|a| a == "--").unwrap() + 1;
    let mut lines = Vec::new();
    while i + 1 < args.len() && args[i] == "-e" {
        lines.push(args[i + 1].clone());
        i += 2;
    }
    let argv = &args[i..];
    let step = lines.iter().find_map(|l| l.trim().strip_prefix("-- step: ")).unwrap().to_string();
    log(format!("{step} {}", argv.join(" ")));
    let mut said = Vec::new();
    let spec = match step.as_str() {
        "open" => std::env::var(OPEN).unwrap_or_default(),
        "export" => {
            log(format!("start {}", now_ms()));
            std::env::var(EXPORT).unwrap_or_default()
        }
        _ => {
            println!("CLOSED");
            std::process::exit(0);
        }
    };
    for token in spec.split(',').filter(|s| !s.is_empty()) {
        let p: Vec<&str> = token.split(':').collect();
        match p[0] {
            "attached" => said.push("ATTACHED".to_string()),
            "started" => said.push("STARTED_BY_US".to_string()),
            "count" => said.push(format!("COUNT {}", p[1])),
            "size" => said.push(format!("SIZE {} {}", p[1], p[2])),
            "doc" => said.push(format!("DOC {DOC}")),
            "exported" => said.push("EXPORTED".to_string()),
            "error" => said.push(format!("ERROR {}", p[1])),
            "refused" => {
                eprintln!("0:10: execution error: Not authorized to send Apple events to Keynote. ({})", p[1]);
                std::process::exit(1);
            }
            "pngs" => {
                let folder = PathBuf::from(&argv[1]);
                std::fs::create_dir_all(&folder).unwrap();
                let (n, w, h): (u32, u32, u32) = (p[1].parse().unwrap(), p[2].parse().unwrap(), p[3].parse().unwrap());
                for i in (1..=n).rev() {
                    image::RgbImage::from_pixel(w, h, image::Rgb([(i * 10) as u8, 0, 0])).save(folder.join(format!("input.{i:03}.png"))).unwrap();
                }
            }
            "sleep" => std::thread::sleep(Duration::from_millis(p[1].parse().unwrap())),
            "hang" => std::thread::sleep(Duration::from_secs(60)),
            _ => panic!("unknown token {token}"),
        }
    }
    if step == "export" {
        log(format!("end {}", now_ms()));
    }
    println!("{}", said.join("\n"));
    std::process::exit(0);
}

struct Fx {
    dir: PathBuf,
    kn: Keynote,
    mark: PathBuf,
    input: PathBuf,
    out: PathBuf,
}

impl Drop for Fx {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

impl Fx {
    /// The input as the export passes it on: its real path.
    fn real_input(&self) -> String {
        std::fs::canonicalize(&self.input).unwrap().display().to_string()
    }
}

fn fixture(open: &str, export: &str) -> Fx {
    let dir = temp_dir("export");
    let work = dir.join("work");
    std::fs::create_dir_all(&work).unwrap();
    let input = work.join("input.key");
    std::fs::write(&input, "deck").unwrap();
    let mark = dir.join("mark");
    let mut kn = Keynote::new();
    kn.fake = Some(Fake {
        exe: std::env::current_exe().unwrap(),
        prefix_args: ["--exact", NAME, "--nocapture", "--"].map(OsString::from).to_vec(),
        env: vec![(OPEN.into(), open.into()), (EXPORT.into(), export.into()), (MARK.into(), mark.display().to_string())],
        timeout: None,
    });
    Fx { out: work.join("slides"), dir, kn, mark, input }
}

fn marks(mark: &Path, word: &str) -> Vec<String> {
    let text = std::fs::read_to_string(mark).unwrap_or_default();
    text.lines().filter_map(|l| Some(l.strip_prefix(word)?.trim().to_string())).collect()
}

fn times(mark: &Path, word: &str) -> Vec<u128> {
    marks(mark, word).iter().map(|t| t.parse().unwrap()).collect()
}

fn quiet(_: bool) {}
fn no_progress(_: usize, _: usize) {}

const OPENS: &str = "attached,started,count:3,size:1920:1080,doc";

#[tokio::test]
async fn export_returns_the_slides_in_order_and_closes_only_our_document() {
    let fx = fixture(OPENS, "pngs:3:192:108,exported");
    let seen = std::sync::Mutex::new(Vec::new());
    let progress = |i: usize, n: usize| seen.lock().unwrap().push((i, n));
    let pngs = fx.kn.export(&fx.input, &fx.out, &quiet, &progress, &CancellationToken::new()).await.unwrap();
    assert_eq!(pngs, ["slide-001.png", "slide-002.png", "slide-003.png"].map(|n| fx.out.join(n)));
    for (i, png) in pngs.iter().enumerate() {
        let red = image::open(png).unwrap().to_rgb8().get_pixel(0, 0)[0];
        assert_eq!(red as usize, (i + 1) * 10, "{png:?} is not slide {}", i + 1);
    }
    assert_eq!(seen.lock().unwrap().last(), Some(&(3, 3)));
    let shots = fx.out.parent().unwrap().join("keynote-export");
    assert_eq!(marks(&fx.mark, "open"), [fx.real_input()]);
    // The next runs use the document's file as Keynote named it.
    assert_eq!(marks(&fx.mark, "export"), [format!("{DOC} {}", shots.display())]);
    assert_eq!(marks(&fx.mark, "close"), [format!("{DOC} 1")]);
    assert!(collect_pngs(&shots).unwrap().is_empty(), "the pictures were moved, not copied");
}

#[tokio::test]
async fn not_allowed_to_control_keynote_says_how_to_allow_it() {
    let fx = fixture("refused:-1743", "");
    let r = fx.kn.export(&fx.input, &fx.out, &quiet, &no_progress, &CancellationToken::new()).await;
    assert_eq!(r, Err(keynote_not_allowed()));
    assert!(marks(&fx.mark, "close").is_empty(), "Keynote never had the file");
    assert!(std::fs::read_to_string(fx.out.parent().unwrap().join("keynote.log")).unwrap().contains("(-1743)"));
}

#[tokio::test]
async fn a_missing_keynote_says_it_could_not_be_started() {
    let fx = fixture("refused:-10814", "");
    let r = fx.kn.export(&fx.input, &fx.out, &quiet, &no_progress, &CancellationToken::new()).await;
    assert_eq!(r, Err(keynote_not_started()));
    assert!(marks(&fx.mark, "close").is_empty());
}

#[tokio::test]
async fn an_osascript_that_cannot_start_says_so_plainly() {
    let mut fx = fixture("", "");
    fx.kn.fake.as_mut().unwrap().exe = fx.dir.join("nope.exe");
    let r = fx.kn.export(&fx.input, &fx.out, &quiet, &no_progress, &CancellationToken::new()).await;
    assert_eq!(r, Err(keynote_not_started()));
    assert_eq!(fx.kn.gate.available_permits(), 1);
}

#[tokio::test]
async fn a_file_keynote_cannot_open_is_closed_by_its_own_path() {
    let fx = fixture("attached,error:-1708", "");
    let r = fx.kn.export(&fx.input, &fx.out, &quiet, &no_progress, &CancellationToken::new()).await;
    assert_eq!(r, Err(keynote_cannot_read()));
    // No DOC line came, so the clean-up looks for the file it was given; Keynote was running, so it stays.
    assert_eq!(marks(&fx.mark, "close"), [format!("{} 0", fx.real_input())]);
    assert!(marks(&fx.mark, "export").is_empty());
}

#[tokio::test]
async fn every_slide_skipped_means_no_slides() {
    let fx = fixture("attached,count:0,size:1920:1080,doc", "");
    let r = fx.kn.export(&fx.input, &fx.out, &quiet, &no_progress, &CancellationToken::new()).await;
    assert_eq!(r, Err(crate::import::strings::pdf_no_slides()));
    assert_eq!(marks(&fx.mark, "close"), [format!("{DOC} 0")]);
}

#[tokio::test]
async fn too_few_pictures_or_the_wrong_shape_are_refused() {
    for export in ["pngs:2:192:108,exported", "pngs:3:100:100,exported", "pngs:3:192:108,error:-50", "pngs:3:192:108"] {
        let fx = fixture(OPENS, export);
        let r = fx.kn.export(&fx.input, &fx.out, &quiet, &no_progress, &CancellationToken::new()).await;
        assert_eq!(r, Err(keynote_cannot_read()), "{export}");
        assert_eq!(marks(&fx.mark, "close"), [format!("{DOC} 1")], "{export}");
    }
}

#[tokio::test]
async fn cancel_during_the_export_closes_our_document() {
    let fx = fixture(OPENS, "hang");
    let cancel = CancellationToken::new();
    let later = cancel.clone();
    let mark = fx.mark.clone();
    tokio::spawn(async move {
        while times(&mark, "start").is_empty() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
        later.cancel();
    });
    let began = Instant::now();
    let r = fx.kn.export(&fx.input, &fx.out, &quiet, &no_progress, &cancel).await;
    assert_eq!(r, Err(crate::import::CANCELLED.to_string()));
    assert!(began.elapsed() < Duration::from_secs(20));
    assert!(times(&fx.mark, "end").is_empty(), "the export ran on");
    assert_eq!(marks(&fx.mark, "close"), [format!("{DOC} 1")]);
    assert_eq!(fx.kn.gate.available_permits(), 1);
}

#[tokio::test]
async fn a_timeout_closes_our_document_without_quitting_a_keynote_we_did_not_start() {
    let mut fx = fixture("attached,count:3,size:1920:1080,doc", "hang");
    // Long enough for the open run to start on a busy computer, short enough for a test.
    fx.kn.fake.as_mut().unwrap().timeout = Some((Duration::from_secs(5), Duration::ZERO));
    let r = fx.kn.export(&fx.input, &fx.out, &quiet, &no_progress, &CancellationToken::new()).await;
    assert_eq!(r, Err(keynote_timeout()));
    assert_eq!(marks(&fx.mark, "close"), [format!("{DOC} 0")]);
}

#[tokio::test]
async fn second_export_waits_for_first() {
    let fx = fixture("attached,count:1,size:1920:1080,doc", "sleep:800,pngs:1:192:108,exported");
    let cancel = CancellationToken::new();
    let seen = std::sync::Mutex::new(Vec::new());
    let note = |w: bool| seen.lock().unwrap().push(w);
    let out2 = fx.dir.join("work2").join("slides");
    let first = fx.kn.export(&fx.input, &fx.out, &quiet, &no_progress, &cancel);
    let second = async {
        tokio::time::sleep(Duration::from_millis(100)).await;
        fx.kn.export(&fx.input, &out2, &note, &no_progress, &cancel).await
    };
    let (a, b) = tokio::join!(first, second);
    assert_eq!(a.unwrap().len(), 1);
    assert_eq!(b.unwrap().len(), 1);
    let (starts, ends) = (times(&fx.mark, "start"), times(&fx.mark, "end"));
    assert_eq!((starts.len(), ends.len()), (2, 2));
    assert!(starts[1] >= ends[0], "the runs overlapped: {starts:?} {ends:?}");
    assert_eq!(*seen.lock().unwrap(), vec![true, false]);
}

/// A dropped export (not cancelled through its token) still closes our document.
#[tokio::test]
async fn a_dropped_export_still_closes_our_document() {
    let fx = fixture(OPENS, "hang");
    let cancel = CancellationToken::new();
    let export = fx.kn.export(&fx.input, &fx.out, &quiet, &no_progress, &cancel);
    let started = async {
        while times(&fx.mark, "start").is_empty() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::select! {
        r = export => panic!("the export ended: {r:?}"),
        () = started => {}
    }
    let began = Instant::now();
    while marks(&fx.mark, "close").is_empty() && began.elapsed() < Duration::from_secs(20) {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(marks(&fx.mark, "close"), [format!("{DOC} 1")]);
    assert_eq!(fx.kn.gate.available_permits(), 1);
}

/// Real Keynote, on a Mac that has it, with `RP_KEYNOTE_SAMPLES` naming a folder of `.key` files. Each must come
/// out as pictures of one size. Skipped quietly anywhere else.
#[cfg(target_os = "macos")]
#[tokio::test]
async fn real_keynote_exports_the_samples() {
    let Some(folder) = std::env::var_os("RP_KEYNOTE_SAMPLES") else { return };
    if !installed() || std::env::var_os("RP_TEST_KEYNOTE").is_none() {
        return;
    }
    let kn = Keynote::new();
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("key")) {
            continue;
        }
        let dir = temp_dir("real");
        let input = dir.join("work").join("input.key");
        std::fs::create_dir_all(input.parent().unwrap()).unwrap();
        std::fs::copy(&path, &input).unwrap();
        let pngs = kn.export(&input, &dir.join("work").join("slides"), &quiet, &no_progress, &CancellationToken::new()).await;
        let pngs = pngs.unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(!pngs.is_empty());
        let first = image::image_dimensions(&pngs[0]).unwrap();
        for png in &pngs {
            assert_eq!(image::image_dimensions(png).unwrap(), first);
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
