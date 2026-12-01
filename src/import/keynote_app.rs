//! Slides to pictures through Keynote itself, on a Mac only, one import at a time. Keynote draws its own slides
//! exactly, so on a Mac that has it this is the truest picture route for a `.key` file.
//! Keynote is driven by `osascript` in three short runs: open (which says how many slides there are and how big),
//! export (every shown slide as a PNG at the document's own size), and close. An AppleScript run says nothing until
//! it ends, so the export is followed by counting the pictures it writes. Like the PowerPoint route, this closes
//! only the document it opened and quits Keynote only when this import started it and nothing else is open;
//! nothing here ever kills Keynote. File paths reach AppleScript only as `on run argv` arguments, never inside the
//! script text, so no file name can change what a script does.
use crate::tr;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::Semaphore;

/// Keynote is addressed by its bundle id, so a renamed or second copy of the app is still the one asked.
pub const BUNDLE_ID: &str = "com.apple.iWork.Keynote";

/// More pictures than this in the export folder is not a real deck; the import stops instead of reading them all.
pub const MAX_PICTURES: usize = 2000;
/// A picture wider or taller than this is refused, so a strange export cannot make the app decode a huge image.
pub const MAX_SIDE: u32 = 16384;
/// What is kept of each osascript output: the scripts print a few short lines.
#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
const MAX_OUTPUT: usize = 64 * 1024;

// What the operator reads. The raw AppleScript error goes to the log, never to the operator.
pub fn waiting_for_keynote() -> String { tr!("Waiting for Keynote…") }
pub fn keynote_timeout() -> String { tr!("Keynote took too long and was stopped. Try again.") }
pub fn keynote_cannot_read() -> String { tr!("Keynote couldn't open this presentation.") }
pub fn keynote_not_started() -> String { tr!("Keynote could not be started.") }
/// macOS asks once whether RustyPresenter may control Keynote; after a "Don't Allow" it refuses without asking.
pub fn keynote_not_allowed() -> String {
    tr!("RustyPresenter isn't allowed to use Keynote. Turn it on in System Settings → Privacy & Security → Automation, then import again.")
}
pub fn keynote_not_available() -> String { tr!("Keynote isn't available on this computer.") }

/// Opens the file given as the only argument and prints, one per line: `ATTACHED` once Keynote answers,
/// `STARTED_BY_US` when Keynote was not running and so may be quit afterwards, `COUNT n` (shown slides, skipped
/// ones left out), `SIZE w h` (the document's slide size) and `DOC path` (the document's file as Keynote names it,
/// which the next runs look for). Any failure adds `ERROR n`, the AppleScript error number.
pub const OPEN_SCRIPT: &str = r#"
-- step: open
on run argv
    set said to {}
    try
        set inputFile to POSIX file (item 1 of argv)
        set wasRunning to application id "com.apple.iWork.Keynote" is running
        tell application id "com.apple.iWork.Keynote"
            set hadOpen to count of documents
            set end of said to "ATTACHED"
            if (not wasRunning) and hadOpen is 0 then set end of said to "STARTED_BY_US"
            with timeout of 900 seconds
                set doc to open inputFile
            end timeout
            set end of said to "COUNT " & (count of (every slide of doc whose skipped is false))
            set end of said to "SIZE " & (width of doc) & " " & (height of doc)
            set end of said to "DOC " & (POSIX path of (file of doc))
        end tell
    on error errText number errNum
        log errText
        set end of said to "ERROR " & errNum
    end try
    set AppleScript's text item delimiters to linefeed
    return said as text
end run
"#;

/// Saves every shown slide of the open document whose file is argument 1 as PNGs in the folder argument 2, which
/// Keynote makes. Prints `EXPORTED`, or `ERROR n`.
pub const EXPORT_SCRIPT: &str = r#"
-- step: export
on run argv
    try
        set docPath to item 1 of argv
        set outFolder to POSIX file (item 2 of argv)
        tell application id "com.apple.iWork.Keynote"
            set doc to missing value
            repeat with d in (get documents)
                try
                    if POSIX path of (file of d) is docPath then
                        set doc to contents of d
                        exit repeat
                    end if
                end try
            end repeat
            if doc is missing value then error "The document is not open." number -1728
            with timeout of 3600 seconds
                export doc to outFolder as slide images with properties {image format:PNG, skipped slides:false}
            end timeout
        end tell
        return "EXPORTED"
    on error errText number errNum
        log errText
        return "ERROR " & errNum
    end try
end run
"#;

/// Closes, without saving, only the document whose file is argument 1. Quits Keynote only when argument 2 is `1`
/// (this import started it) and nothing else is open. A Keynote that is not running is left alone, so the clean-up
/// never starts one. Prints `CLOSED`, or `ERROR n`.
pub const CLOSE_SCRIPT: &str = r#"
-- step: close
on run argv
    try
        set docPath to item 1 of argv
        set startedByUs to (item 2 of argv) is "1"
        if not (application id "com.apple.iWork.Keynote" is running) then return "CLOSED"
        tell application id "com.apple.iWork.Keynote"
            with timeout of 120 seconds
                repeat with d in (get documents)
                    try
                        if POSIX path of (file of d) is docPath then
                            close (contents of d) saving no
                            exit repeat
                        end if
                    end try
                end repeat
                if startedByUs and (count of documents) is 0 then quit
            end timeout
        end tell
        return "CLOSED"
    on error errText number errNum
        log errText
        return "ERROR " & errNum
    end try
end run
"#;

/// Everything the scripts printed in one run. Lines that are not part of the protocol are ignored.
#[derive(Debug, Default, PartialEq)]
pub struct Said {
    pub attached: bool,
    pub started: bool,
    pub count: Option<usize>,
    pub size: Option<(f32, f32)>,
    pub doc: Option<String>,
    pub exported: bool,
    pub closed: bool,
    pub error: Option<i32>,
}

/// Reads a script's output (see the scripts for the lines).
pub fn read_said(out: &str) -> Said {
    let mut said = Said::default();
    for line in out.lines() {
        let line = line.trim_end_matches('\r');
        // A path may hold spaces, so DOC keeps the whole rest of the line. Only a full path is believed.
        if let Some(doc) = line.strip_prefix("DOC ") {
            if doc.starts_with('/') && !doc.contains('\0') {
                said.doc = Some(doc.to_string());
            }
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().take(4).collect();
        match words.as_slice() {
            ["ATTACHED"] => said.attached = true,
            ["STARTED_BY_US"] => said.started = true,
            ["EXPORTED"] => said.exported = true,
            ["CLOSED"] => said.closed = true,
            ["COUNT", n] => said.count = n.parse().ok(),
            ["SIZE", w, h] => said.size = slide_size(w, h),
            ["ERROR", n] => said.error = n.parse().ok(),
            _ => {}
        }
    }
    said
}

/// A slide size from AppleScript's numbers, which some languages write with a decimal comma.
fn slide_size(w: &str, h: &str) -> Option<(f32, f32)> {
    let num = |s: &str| s.replace(',', ".").parse::<f32>().ok().filter(|n| n.is_finite() && *n > 0.0 && *n < 100_000.0);
    Some((num(w)?, num(h)?))
}

/// The AppleScript error number at the end of osascript's message, as in `execution error: … (-1743)`.
pub fn error_code(text: &str) -> Option<i32> {
    let end = text.rfind(')')?;
    let start = text[..end].rfind('(')?;
    text[start + 1..end].trim().parse().ok()
}

/// What went wrong, as far as the operator needs to know.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    /// macOS has not let RustyPresenter control Keynote (Privacy & Security → Automation).
    NotAllowed,
    /// Keynote is missing or did not answer.
    NotStarted,
    /// Keynote answered but could not open or export the file.
    CannotRead,
}

/// Sorts an AppleScript error number. `attached` says Keynote had already answered.
pub fn failure(code: Option<i32>, attached: bool) -> Failure {
    match code {
        // errAEEventNotPermitted, and errAEEventWouldRequireUserConsent.
        Some(-1743 | -1744) => Failure::NotAllowed,
        // The app is not running, not found, or could not be launched.
        Some(-600 | -609 | -10810 | -10814) => Failure::NotStarted,
        _ if !attached => Failure::NotStarted,
        _ => Failure::CannotRead,
    }
}

pub fn message(failure: Failure) -> String {
    match failure {
        Failure::NotAllowed => keynote_not_allowed(),
        Failure::NotStarted => keynote_not_started(),
        Failure::CannotRead => keynote_cannot_read(),
    }
}

/// osascript's arguments: each non-blank script line as its own `-e`, then the script's `argv`. The paths are
/// separate arguments, never part of the script, and no shell is involved.
pub fn script_args(script: &str, argv: &[&OsStr]) -> Vec<OsString> {
    let mut args = Vec::new();
    for line in script.lines().filter(|l| !l.trim().is_empty()) {
        args.push(OsString::from("-e"));
        args.push(OsString::from(line));
    }
    args.extend(argv.iter().map(|a| a.to_os_string()));
    args
}

/// The slide number of an exported picture: the digits at the end of its name, as in `input.001.png`. Hidden
/// files (`.DS_Store`, `._input.001.png`) and other file types have none.
pub fn slide_number(name: &str) -> Option<u32> {
    if name.starts_with('.') || name.len() < 4 || !name.is_char_boundary(name.len() - 4) {
        return None;
    }
    let (stem, ext) = name.split_at(name.len() - 4);
    if !ext.eq_ignore_ascii_case(".png") {
        return None;
    }
    let digits = stem.len() - stem.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    if digits == 0 || digits > 6 {
        return None;
    }
    stem[stem.len() - digits..].parse().ok()
}

/// The pictures in slide order (by number, so `input.010.png` comes after `input.002.png`). `None` when a name has
/// no number or two pictures share one: then the order is not known, and a wrong order is worse than none.
pub fn in_slide_order(files: Vec<PathBuf>) -> Option<Vec<PathBuf>> {
    let mut numbered = Vec::with_capacity(files.len());
    for path in files {
        let n = slide_number(path.file_name()?.to_str()?)?;
        numbered.push((n, path));
    }
    numbered.sort_by_key(|(n, _)| *n);
    if numbered.windows(2).any(|w| w[0].0 == w[1].0) {
        return None;
    }
    Some(numbered.into_iter().map(|(_, p)| p).collect())
}

/// The PNGs Keynote wrote under `dir`, also one folder down (older Keynotes made a folder named after the
/// document). Links are not followed and hidden files are skipped. Stops at `MAX_PICTURES`, and after looking at a
/// bounded number of entries, so a strange folder cannot keep the import busy.
pub fn collect_pngs(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut looked = 0usize;
    let mut folders = vec![(dir.to_path_buf(), 0u8)];
    while let Some((folder, depth)) = folders.pop() {
        for entry in std::fs::read_dir(&folder)? {
            looked += 1;
            if looked > MAX_PICTURES * 4 {
                return Err(std::io::Error::other("too many files in the export folder"));
            }
            let entry = entry?;
            let kind = entry.file_type()?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with('.') {
                continue;
            }
            if kind.is_dir() && depth == 0 {
                folders.push((entry.path(), 1));
            } else if kind.is_file() && name.to_ascii_lowercase().ends_with(".png") {
                if found.len() >= MAX_PICTURES {
                    return Err(std::io::Error::other("too many pictures"));
                }
                found.push(entry.path());
            }
        }
    }
    Ok(found)
}

/// Whether an exported picture of `got` pixels belongs to a slide of `size`: a sane size with the slide's shape
/// (Keynote may draw at twice the size on a Retina Mac, so only the shape is checked).
pub fn fits(got: (u32, u32), size: (f32, f32)) -> bool {
    let (w, h) = got;
    if w == 0 || h == 0 || w > MAX_SIDE || h > MAX_SIDE {
        return false;
    }
    let want = size.0 / size.1;
    let have = w as f32 / h as f32;
    ((have - want) / want).abs() < 0.02
}

/// Where Keynote normally lives: the shared Applications folder, then the user's own.
pub fn candidates(home: Option<&Path>) -> Vec<PathBuf> {
    let mut dirs = vec![PathBuf::from("/Applications/Keynote.app")];
    if let Some(home) = home {
        dirs.push(home.join("Applications").join("Keynote.app"));
    }
    dirs
}

/// The first app path in `mdfind`'s output.
pub fn first_app(out: &str) -> Option<PathBuf> {
    out.lines().map(str::trim).find(|l| l.starts_with('/') && l.ends_with(".app")).map(PathBuf::from)
}

/// Is Keynote on this Mac? Looks in the usual places first, then asks Spotlight (for at most 3 s), so it is only
/// ever called off the UI thread (`Converters::keynote`).
#[cfg(target_os = "macos")]
pub fn installed() -> bool {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    candidates(home.as_deref()).iter().any(|app| app.join("Contents").join("Info.plist").is_file()) || spotlight().is_some()
}

/// Only a Mac has Keynote.
#[cfg(not(target_os = "macos"))]
pub fn installed() -> bool {
    false
}

/// Asks Spotlight for Keynote by its bundle id. A slow or stuck Spotlight is stopped after 3 s.
#[cfg(target_os = "macos")]
fn spotlight() -> Option<PathBuf> {
    use std::io::Read;
    use std::process::{Command, Stdio};
    let query = format!("kMDItemCFBundleIdentifier == '{BUNDLE_ID}'");
    let mut child = Command::new("/usr/bin/mdfind").arg(query).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let began = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if began.elapsed() < Duration::from_secs(3) => std::thread::sleep(Duration::from_millis(50)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
        }
    }
    // The child has ended, so this reads only what is already in the pipe.
    let mut out = Vec::new();
    child.stdout.take()?.take(MAX_OUTPUT as u64).read_to_end(&mut out).ok()?;
    first_app(&String::from_utf8_lossy(&out)).filter(|app| app.is_dir())
}

pub struct Keynote {
    /// One permit: every import shares the user's single Keynote.
    #[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
    gate: Semaphore,
    #[cfg(test)]
    fake: Option<Fake>,
}

/// osascript's stand-in in tests: the test binary run again (`tests::fake_osascript`).
#[cfg(test)]
#[derive(Clone)]
struct Fake {
    exe: PathBuf,
    prefix_args: Vec<OsString>,
    env: Vec<(String, String)>,
    /// Replaces `timeout_for`: a base plus a time per slide, so a hang stops in milliseconds.
    timeout: Option<(Duration, Duration)>,
}

impl Keynote {
    pub fn new() -> Keynote {
        Keynote {
            gate: Semaphore::new(1),
            #[cfg(test)]
            fake: None,
        }
    }

    /// 60 s plus 10 s per slide, at most 600 s, as for PowerPoint. Before the slides are counted it is 0.
    pub fn timeout_for(slides: usize) -> Duration {
        Duration::from_secs((60 + 10 * slides as u128).min(600) as u64)
    }
}

impl Default for Keynote {
    fn default() -> Self {
        Self::new()
    }
}

/// Off a Mac there is no Keynote to ask. (Test builds use the real code with a fake osascript on every system.)
#[cfg(not(any(target_os = "macos", test)))]
impl Keynote {
    pub async fn export(&self, _: &Path, _: &Path, _: &(dyn Fn(bool) + Sync), _: &(dyn Fn(usize, usize) + Sync), _: &tokio_util::sync::CancellationToken) -> Result<Vec<PathBuf>, String> {
        Err(keynote_not_available())
    }
}

#[cfg(any(target_os = "macos", test))]
mod run {
    use super::*;
    use crate::import::{CANCELLED, strings};
    use crate::platform::proc::{Stop, spawn_tree};
    use std::process::{ExitStatus, Stdio};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::io::{AsyncRead, AsyncReadExt};
    use tokio::sync::SemaphorePermit;
    use tokio::time::Instant;
    use tokio_util::sync::CancellationToken;

    /// By full path, so an `osascript` elsewhere on PATH is never the one started.
    const OSASCRIPT: &str = "/usr/bin/osascript";
    /// How often the export folder is counted for the progress bar.
    const POLL: Duration = Duration::from_millis(250);
    pub(super) const CLEANUP_TIMEOUT: Duration = Duration::from_secs(30);
    /// How long the output is still read after a run ends or is stopped.
    const READ_GRACE: Duration = Duration::from_secs(2);

    /// One osascript run that ended by itself.
    struct Ran {
        status: ExitStatus,
        said: Said,
        /// What osascript wrote to stderr: the AppleScript error text.
        err: String,
    }

    impl Keynote {
        fn timeout(&self, slides: usize) -> Duration {
            #[cfg(test)]
            if let Some((base, per)) = self.fake.as_ref().and_then(|f| f.timeout) {
                return base + per * slides.min(1000) as u32;
            }
            Self::timeout_for(slides)
        }

        /// Saves each shown slide of `input` (a `.key` file or package) as `out/slide-001.png`…, at the size
        /// Keynote draws them; the caller scales them if it needs another size. Keynote's own folder and the log
        /// (`keynote.log`) go in `out`'s parent, the import's work folder. `waiting(true)` is called if another
        /// import holds Keynote, and `waiting(false)` when this one gets it. `progress(i, n)` follows the export.
        /// Stop it through `cancel`: a dropped future still closes our document, but without waiting for that.
        pub async fn export(&self, input: &Path, out: &Path, waiting: &(dyn Fn(bool) + Sync), progress: &(dyn Fn(usize, usize) + Sync), cancel: &CancellationToken) -> Result<Vec<PathBuf>, String> {
            let _permit = self.enter(waiting, cancel).await?;
            let work = out.parent().unwrap_or(out);
            let shots = work.join("keynote-export");
            let log = work.join("keynote.log");
            // The real path (on a Mac /var is /private/var), which is how Keynote will name the document's file.
            let input = std::fs::canonicalize(input).map_err(|e| fail(Failure::CannotRead, e))?;
            std::fs::create_dir_all(out).map_err(|e| fail(Failure::NotStarted, e))?;
            let _ = std::fs::remove_dir_all(&shots);
            let began = Instant::now();
            let mut job = Unfinished { kn: self, doc: input.clone().into_os_string(), started: false, armed: true };

            let opened = self.step(OPEN_SCRIPT, &[input.as_os_str()], began + self.timeout(0), cancel, &|| {}, &log).await;
            let opened = match opened {
                Ok(ran) => ran,
                Err(stop) => return Err(self.stopped(stop, &mut job, &log).await),
            };
            let said = &opened.said;
            job.started = said.started;
            if let Some(doc) = &said.doc {
                job.doc = OsString::from(doc);
            }
            let code = said.error.or_else(|| error_code(&opened.err));
            if !said.attached {
                // Keynote never got the file, so there is nothing of ours to close.
                job.armed = false;
                return Err(fail(failure(code, false), first_line(&opened.err)));
            }
            let (Some(count), Some(size), Some(_)) = (said.count, said.size, &said.doc) else {
                return Err(self.failed(&mut job, code, first_line(&opened.err), &log).await);
            };
            if said.error.is_some() || !opened.status.success() {
                return Err(self.failed(&mut job, code, first_line(&opened.err), &log).await);
            }
            if count == 0 {
                self.cleanup(&mut job, &log).await;
                return Err(strings::pdf_no_slides());
            }
            if count > MAX_PICTURES {
                return Err(self.failed(&mut job, None, &format!("{count} slides"), &log).await);
            }

            let deadline = began + self.timeout(count);
            let shown = AtomicUsize::new(0);
            let tick = || {
                let n = collect_pngs(&shots).map_or(0, |f| f.len()).min(count);
                if shown.swap(n, Ordering::Relaxed) != n {
                    progress(n, count);
                }
            };
            let exported = self.step(EXPORT_SCRIPT, &[job.doc.as_os_str(), shots.as_os_str()], deadline, cancel, &tick, &log).await;
            let exported = match exported {
                Ok(ran) => ran,
                Err(stop) => return Err(self.stopped(stop, &mut job, &log).await),
            };
            // Keynote is done with the file either way; close it before the pictures are checked.
            self.cleanup(&mut job, &log).await;
            if !exported.status.success() || !exported.said.exported || exported.said.error.is_some() {
                let code = exported.said.error.or_else(|| error_code(&exported.err));
                return Err(fail(failure(code, true), first_line(&exported.err)));
            }
            let pngs = finish(&shots, out, count, size)?;
            if shown.load(Ordering::Relaxed) != count {
                progress(count, count);
            }
            Ok(pngs)
        }

        async fn enter(&self, waiting: &(dyn Fn(bool) + Sync), cancel: &CancellationToken) -> Result<SemaphorePermit<'_>, String> {
            if cancel.is_cancelled() {
                return Err(CANCELLED.to_string());
            }
            if let Ok(permit) = self.gate.try_acquire() {
                return Ok(permit);
            }
            waiting(true);
            let permit = tokio::select! {
                biased;
                _ = cancel.cancelled() => return Err(CANCELLED.to_string()),
                permit = self.gate.acquire() => permit.map_err(|e| fail(Failure::NotStarted, e))?,
            };
            waiting(false);
            Ok(permit)
        }

        /// Runs one script until it ends, `until` passes or `cancel` fires (both kill it). `tick` runs every
        /// `POLL` meanwhile. stderr is added to the log.
        async fn step(&self, script: &str, argv: &[&OsStr], until: Instant, cancel: &CancellationToken, tick: &(dyn Fn() + Sync), log: &Path) -> Result<Ran, Stop> {
            let mut cmd = self.command();
            cmd.args(script_args(script, argv)).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
            let mut tree = spawn_tree(tokio::process::Command::from(cmd)).map_err(|e| Stop::Io(e.to_string()))?;
            let (stdout, stderr) = (tree.stdout(), tree.stderr());
            let (ended, read) = {
                let wait = tree.wait(until.saturating_duration_since(Instant::now()), cancel);
                tokio::pin!(wait);
                let mut ticks = tokio::time::interval(POLL);
                let waited = async {
                    loop {
                        tokio::select! {
                            ended = &mut wait => break ended,
                            _ = ticks.tick() => tick(),
                        }
                    }
                };
                // Read while it runs, so a full pipe never stalls it; a stopped run's pipes close when it dies.
                let reads = tokio::time::timeout_at(until + READ_GRACE, async { tokio::join!(read_capped(stdout), read_capped(stderr)) });
                tokio::join!(waited, reads)
            };
            let (out, err) = read.unwrap_or_default();
            append_log(log, script, &err);
            Ok(Ran { status: ended?, said: read_said(&out), err })
        }

        /// After a stop: closes our document, then says why the import ended.
        async fn stopped(&self, stop: Stop, job: &mut Unfinished<'_>, log: &Path) -> String {
            self.cleanup(job, log).await;
            match stop {
                Stop::Timeout => keynote_timeout(),
                Stop::Cancelled => CANCELLED.to_string(),
                Stop::Io(e) => fail(Failure::NotStarted, e),
            }
        }

        /// After Keynote answered but failed: closes our document, then says what went wrong.
        async fn failed(&self, job: &mut Unfinished<'_>, code: Option<i32>, why: &str, log: &Path) -> String {
            self.cleanup(job, log).await;
            fail(failure(code, true), why)
        }

        /// Closes our document, and quits Keynote only if this import started it and nothing else is open. Not
        /// cancellable: it is what makes a stop safe. A failure is logged and Keynote is left alone.
        async fn cleanup(&self, job: &mut Unfinished<'_>, log: &Path) {
            let flag = OsStr::new(if job.started { "1" } else { "0" });
            let until = Instant::now() + CLEANUP_TIMEOUT;
            match self.step(CLOSE_SCRIPT, &[job.doc.as_os_str(), flag], until, &CancellationToken::new(), &|| {}, log).await {
                Ok(ran) if ran.status.success() && ran.said.closed => {}
                Ok(ran) => eprintln!("Keynote clean-up ended with {} ({}); our document may still be open.", ran.status, first_line(&ran.err)),
                Err(stop) => eprintln!("Keynote clean-up failed ({stop:?}); our document may still be open."),
            }
            job.armed = false;
        }

        /// A std command, so `Unfinished` can start one outside the runtime; `Command::from` makes it async.
        fn command(&self) -> std::process::Command {
            #[cfg(test)]
            if let Some(fake) = &self.fake {
                let mut cmd = std::process::Command::new(&fake.exe);
                cmd.args(&fake.prefix_args).envs(fake.env.iter().map(|(k, v)| (k, v)));
                return cmd;
            }
            std::process::Command::new(OSASCRIPT)
        }
    }

    /// An export that may have our document open in Keynote and has not closed it yet. If the export future is
    /// dropped instead of cancelled, this starts the close on its own thread, with the same time limit.
    struct Unfinished<'a> {
        kn: &'a Keynote,
        /// Our document's file, as Keynote names it once the open run said so.
        doc: OsString,
        started: bool,
        armed: bool,
    }

    impl Drop for Unfinished<'_> {
        fn drop(&mut self) {
            if !self.armed {
                return;
            }
            let flag = OsStr::new(if self.started { "1" } else { "0" });
            let mut cmd = self.kn.command();
            cmd.args(script_args(CLOSE_SCRIPT, &[self.doc.as_os_str(), flag])).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
            let mut child = match cmd.spawn() {
                Ok(child) => child,
                Err(e) => return eprintln!("Keynote clean-up failed ({e}); our document may still be open."),
            };
            std::thread::spawn(move || {
                let began = std::time::Instant::now();
                loop {
                    match child.try_wait() {
                        Ok(Some(_)) => return,
                        Ok(None) if began.elapsed() < CLEANUP_TIMEOUT => std::thread::sleep(Duration::from_millis(50)),
                        Ok(None) | Err(_) => {
                            let _ = child.kill();
                            let _ = child.wait();
                            return eprintln!("Keynote clean-up did not finish; our document may still be open.");
                        }
                    }
                }
            });
        }
    }

    /// The pictures of an export that ended by itself, checked against the open run's count and size, moved to
    /// `out/slide-001.png`… in slide order.
    fn finish(shots: &Path, out: &Path, count: usize, size: (f32, f32)) -> Result<Vec<PathBuf>, String> {
        let found = collect_pngs(shots).map_err(|e| fail(Failure::CannotRead, e))?;
        let ordered = in_slide_order(found).ok_or_else(|| fail(Failure::CannotRead, "a picture name without a slide number"))?;
        if ordered.len() != count {
            return Err(fail(Failure::CannotRead, format!("{} pictures for {count} slides", ordered.len())));
        }
        let mut first = None;
        for png in &ordered {
            let got = image::image_dimensions(png).map_err(|e| fail(Failure::CannotRead, e))?;
            if !fits(got, size) || *first.get_or_insert(got) != got {
                return Err(fail(Failure::CannotRead, format!("{} is {got:?} for a {size:?} slide", png.display())));
            }
        }
        let mut pngs = Vec::with_capacity(count);
        for (i, png) in ordered.iter().enumerate() {
            let to = out.join(format!("slide-{:03}.png", i + 1));
            if let Err(e) = std::fs::rename(png, &to) {
                eprintln!("Keynote export: {} could not be moved: {e}", png.display());
                return Err(strings::slide_not_saved());
            }
            pngs.push(to);
        }
        Ok(pngs)
    }

    /// Logs the detail and gives the operator's words for `failure`.
    fn fail(failure: Failure, why: impl std::fmt::Display) -> String {
        eprintln!("Keynote export failed ({failure:?}): {why}");
        message(failure)
    }

    fn first_line(text: &str) -> &str {
        text.lines().find(|l| !l.trim().is_empty()).unwrap_or("")
    }

    /// Keeps the first `MAX_OUTPUT` bytes and reads on to the end, so the program never waits on a full pipe.
    async fn read_capped(pipe: Option<impl AsyncRead + Unpin>) -> String {
        let Some(mut pipe) = pipe else { return String::new() };
        let mut kept = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            match pipe.read(&mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let room = MAX_OUTPUT.saturating_sub(kept.len());
                    kept.extend_from_slice(&buf[..n.min(room)]);
                }
            }
        }
        String::from_utf8_lossy(&kept).into_owned()
    }

    /// Adds one run's stderr to the log, under the step's name.
    fn append_log(log: &Path, script: &str, err: &str) {
        use std::io::Write;
        if err.trim().is_empty() {
            return;
        }
        let step = script.lines().find_map(|l| l.trim().strip_prefix("-- step: ")).unwrap_or("?");
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(log) {
            let _ = writeln!(file, "[{step}] {}", err.trim_end());
        }
    }
}

#[cfg(test)]
#[path = "keynote_app_tests.rs"]
mod tests;
