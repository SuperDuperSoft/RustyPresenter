//! The PC's own sound in a livestream (Jake, November 14, 2026: "we get to decide devices"). Settings →
//! Livestream picks one of the computer's sound outputs; what plays on it (videos, songs, audio items, and anything
//! else sent to that output) is captured as it plays (Windows' "loopback" of the output) and sent to the recorder's
//! FFmpeg over a local connection FFmpeg listens on. The sound input chosen for the recording (a sound board) is
//! mixed in by FFmpeg (`record::args`).
//!
//! Windows sends nothing from an output while it is silent, and FFmpeg would then wait for sound and hold the
//! picture back. So the gaps are filled with silence, by the clock: the stream always has a second of sound for
//! every second of picture.
//!
//! Linux: what an output plays is its "monitor" source in PulseAudio or PipeWire, read like a sound input
//! (`board_feed`), which fills the gaps the same way. macOS 14.2 and later: a Core Audio process tap of everything
//! the Mac plays (`mac_tap`). Older macOS, or a tap that does not start: a loopback device (BlackHole, free) is read
//! as a sound input instead (`record::devices::mac_loopback`). Without one, `start` says what to install, and the
//! stream goes out without the PC's sound.
use std::path::Path;
use std::time::Duration;

/// How the captured sound is written: as FFmpeg reads raw sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Format {
    /// FFmpeg's name for the samples: "f32le" or "s16le".
    pub samples: &'static str,
    pub rate: u32,
    pub channels: u16,
}

impl Format {
    pub fn frame_bytes(&self) -> usize { self.channels as usize * if self.samples == "f32le" { 4 } else { 2 } }
}

/// What FFmpeg is told to read: the format, and the local port it listens on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Feed { pub format: Format, pub port: u16 }

impl Feed {
    /// FFmpeg's input arguments for the feed.
    pub fn input_args(&self) -> Vec<String> {
        vec!["-f".into(), self.format.samples.into(), "-ar".into(), self.format.rate.to_string(), "-ac".into(), self.format.channels.to_string(),
            "-thread_queue_size".into(), "1024".into(), "-i".into(), format!("tcp://127.0.0.1:{}?listen=1", self.port)]
    }
}

/// Wait this long between looks for new sound; the gap filler keeps up to this much behind the clock.
const LOOK_EVERY: Duration = Duration::from_millis(10);
/// Silence is put in once the sound is this far behind the clock (Windows hands sound over every 10 ms or so).
const GAP: Duration = Duration::from_millis(60);
/// The connection FFmpeg listens on is tried for this long (it opens its inputs one after the other).
const CONNECT_FOR: Duration = Duration::from_secs(30);

/// How many frames of silence to put in now, so the sound written keeps up with the clock: none while it is less
/// than `GAP` behind; else up to `LOOK_EVERY` behind.
pub fn silence_needed(elapsed: Duration, written_frames: u64, rate: u32) -> u64 {
    let due = (elapsed.as_secs_f64() * rate as f64) as u64;
    let behind = due.saturating_sub(written_frames);
    if behind < (GAP.as_secs_f64() * rate as f64) as u64 { return 0 }
    behind - (LOOK_EVERY.as_secs_f64() * rate as f64) as u64
}

/// The device id Windows knows an output by, from the name the app keeps (`wasapi/{…}`); empty: the computer's
/// default output.
pub fn device_id(name: &str) -> &str { name.strip_prefix("wasapi/").unwrap_or("") }

/// Linux: the PulseAudio/PipeWire source that carries what output `name` plays. mpv calls an output
/// `pipewire/<sink>` or `pulse/<sink>`, and its monitor is `<sink>.monitor`; the default output's is
/// `@DEFAULT_MONITOR@` (also for an output named another way).
pub fn monitor_of(name: &str) -> String {
    match name.strip_prefix("pipewire/").or_else(|| name.strip_prefix("pulse/")).filter(|s| !s.is_empty()) {
        Some(sink) if sink.ends_with(".monitor") => sink.to_string(),
        Some(sink) => format!("{sink}.monitor"),
        None => "@DEFAULT_MONITOR@".into(),
    }
}

/// The loudest sample of `bytes` in `format`, on the 16-bit scale (0 to 32767), for the meter.
pub fn peak(format: &Format, bytes: &[u8]) -> i32 {
    if format.samples == "f32le" {
        let m = bytes.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]).abs()).fold(0.0f32, f32::max);
        (m.min(1.0) * 32_767.0) as i32
    } else {
        super::board_feed::peak(bytes)
    }
}

/// A capture under way. Dropping it stops it.
pub struct Capture {
    pub feed: Feed,
    /// How loud what goes out is, for the meter (0 while muted).
    pub level: std::sync::Arc<super::level::Level>,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
    /// macOS and Linux: the sound is read as a sound input.
    board: Option<super::board_feed::Board>,
    /// macOS 14.2 and later: stops the Mac's own capture (`mac_tap`).
    #[allow(dead_code)]
    other: Option<Box<dyn FnMut() + Send>>,
}

impl Capture {
    pub fn stop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        if let Some(t) = self.thread.take() { let _ = t.join(); }
        if let Some(mut b) = self.board.take() { b.stop() }
        if let Some(mut s) = self.other.take() { s() }
    }
}

/// Whether a Mac with macOS `version` ("14.2.1") can hear what it plays without a loopback device: a Core Audio
/// process tap, from macOS 14.2.
pub fn mac_tap_works(version: &str) -> bool {
    let mut n = version.trim().split('.').map(|p| p.parse::<u32>().unwrap_or(0));
    let (major, minor) = (n.next().unwrap_or(0), n.next().unwrap_or(0));
    (major, minor) >= (14, 2)
}

/// Sound handed over as float buffers (`(channels, samples)`: one interleaved buffer, or one buffer per channel)
/// as interleaved stereo float bytes: mono is put on both sides, more than two channels keep the first two.
pub fn to_stereo(buffers: &[(u32, &[f32])]) -> Vec<u8> {
    let mut out: Vec<u8> = vec![];
    let mut put = |l: f32, r: f32| { out.extend_from_slice(&l.to_le_bytes()); out.extend_from_slice(&r.to_le_bytes()) };
    match buffers {
        [] => {}
        [(ch, s)] => {
            let ch = (*ch).max(1) as usize;
            for f in s.chunks_exact(ch) { put(f[0], if ch > 1 { f[1] } else { f[0] }) }
        }
        [(_, l), (_, r), ..] => for (a, b) in l.iter().zip(r.iter()) { put(*a, *b) },
    }
    out
}

impl Drop for Capture {
    fn drop(&mut self) { self.stop() }
}

/// Starts capturing output `device` (the app's name for it; empty: the default output). Returns once the format is
/// known; the sound goes out when FFmpeg starts listening on `Capture::feed`. `ffmpeg` reads it on macOS and Linux.
/// Silence goes out in its place while `mute` is set (the stream's Mute button).
pub fn start(ffmpeg: &Path, device: &str, mute: std::sync::Arc<std::sync::atomic::AtomicBool>) -> Result<Capture, String> {
    #[cfg(windows)]
    { let _ = ffmpeg; windows::start(device_id(device).to_string(), mute) }
    #[cfg(not(windows))]
    {
        // macOS 14.2 and later: the Mac's own capture; a loopback device (BlackHole) if it cannot start.
        #[cfg(target_os = "macos")]
        if mac_tap_works(&super::mac_tap::version()) {
            match super::mac_tap::start(device, mute.clone()) {
                Ok((feed, level, stop)) => return Ok(Capture { feed, level, stop: Default::default(), thread: None, board: None, other: Some(stop) }),
                Err(e) => eprintln!("pc sound: the Mac's own capture did not start ({e}); a loopback device is looked for"),
            }
        }
        let (format, name) = source(ffmpeg, device)?;
        let board = super::board_feed::start(ffmpeg.to_path_buf(), format, &name, mute)?;
        Ok(Capture { feed: board.feed, level: board.level.clone(), stop: Default::default(), thread: None, board: Some(board), other: None })
    }
}

/// macOS and Linux: the sound input that carries what output `device` plays, as `(FFmpeg input format, name)`.
#[cfg(not(windows))]
fn source(ffmpeg: &Path, device: &str) -> Result<(&'static str, String), String> {
    use crate::platform::tools::{OS, Os};
    use crate::record::{args, devices, run::ask_ffmpeg};
    if OS == Os::Linux { return Ok(("pulse", monitor_of(device))) }
    let inputs = ask_ffmpeg(ffmpeg, &args::list_inputs_args(OS)).map(|out| args::parse_inputs(OS, &out)).unwrap_or_default();
    devices::mac_loopback(device, &inputs).map(|i| (args::input_format(OS), i.name.clone())).ok_or_else(super::tr::mac_needs_loopback)
}

#[cfg(windows)]
mod windows {
    use super::*;
    use std::io::Write;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Instant;
    use ::windows::Win32::Media::Audio::{AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, IAudioCaptureClient, IAudioClient,
        IMMDeviceEnumerator, MMDeviceEnumerator, WAVEFORMATEX, eConsole, eRender};
    use ::windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree};
    use ::windows::core::HSTRING;

    struct Opened { client: IAudioClient, capture: IAudioCaptureClient, format: Format }

    /// Opens the output for loopback capture. COM must be set up on this thread.
    unsafe fn open(id: &str) -> Result<Opened, String> {
        let e = |what: &str, err: ::windows::core::Error| format!("{what}: {err}");
        // SAFETY: plain COM calls on this thread's apartment; the format Windows allocates is copied and freed.
        unsafe {
            let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(|x| e("the sound devices", x))?;
            let device = if id.is_empty() { devices.GetDefaultAudioEndpoint(eRender, eConsole) } else { devices.GetDevice(&HSTRING::from(id)) }
                .map_err(|x| e("the sound output", x))?;
            let client: IAudioClient = device.Activate(CLSCTX_ALL, None).map_err(|x| e("the sound output", x))?;
            let mix = client.GetMixFormat().map_err(|x| e("the sound format", x))?;
            let w: WAVEFORMATEX = *mix;
            let tag = w.wFormatTag;
            let bits = w.wBitsPerSample;
            let samples = match (tag, bits) {
                (3, 32) | (0xFFFE, 32) => Some("f32le"),
                (1, 16) | (0xFFFE, 16) => Some("s16le"),
                _ => None,
            };
            let format = samples.map(|samples| Format { samples, rate: w.nSamplesPerSec, channels: w.nChannels });
            // A one-second buffer: the reader looks every 10 ms.
            let init = client.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, 10_000_000, 0, mix, None);
            CoTaskMemFree(Some(mix as *const core::ffi::c_void));
            let format = format.ok_or_else(|| format!("the sound output's format is not one that can be sent ({bits}-bit, tag {tag})"))?;
            init.map_err(|x| e("capturing the sound output", x))?;
            let capture: IAudioCaptureClient = client.GetService().map_err(|x| e("capturing the sound output", x))?;
            Ok(Opened { client, capture, format })
        }
    }

    pub fn start(id: String, mute: Arc<AtomicBool>) -> Result<Capture, String> {
        let port = crate::platform::ports::tcp().map_err(|e| e.to_string())?;
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, rx) = std::sync::mpsc::channel::<Result<Format, String>>();
        let s = stop.clone();
        let level: Arc<super::super::level::Level> = Arc::default();
        let l = level.clone();
        let thread = std::thread::Builder::new().name("pc-sound".into()).spawn(move || {
            // SAFETY: COM is set up for this thread only, before any COM call on it.
            let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            // SAFETY: COM is set up above.
            let opened = match unsafe { open(&id) } {
                Ok(o) => o,
                Err(e) => { let _ = tx.send(Err(e)); return }
            };
            let _ = tx.send(Ok(opened.format));
            run(&id, opened, port, &s, &mute, &l);
        }).map_err(|e| e.to_string())?;
        match rx.recv() {
            Ok(Ok(format)) => Ok(Capture { feed: Feed { format, port }, level, stop, thread: Some(thread), board: None, other: None }),
            Ok(Err(e)) => { let _ = thread.join(); Err(e) }
            Err(_) => { let _ = thread.join(); Err("the sound capture ended".into()) }
        }
    }

    /// How long after the output was lost (unplugged, switched off, its format changed) it is opened again.
    const REOPEN: Duration = Duration::from_secs(2);

    /// Reads every packet waiting into `buf` (whole frames of `frame` bytes): the frames read, or Windows' error
    /// (the output went away).
    ///
    /// SAFETY: `o` was opened and started on this thread's COM apartment.
    unsafe fn read(o: &Opened, frame: usize, buf: &mut Vec<u8>) -> ::windows::core::Result<u64> {
        let mut heard = 0u64;
        // SAFETY: the buffer Windows lends is read for `frames` frames and handed back at once.
        unsafe {
            while o.capture.GetNextPacketSize()? > 0 {
                let (mut data, mut frames, mut flags) = (std::ptr::null_mut::<u8>(), 0u32, 0u32);
                o.capture.GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
                let n = frames as usize * frame;
                if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || data.is_null() {
                    buf.resize(buf.len() + n, 0);
                } else {
                    buf.extend_from_slice(std::slice::from_raw_parts(data, n));
                }
                let _ = o.capture.ReleaseBuffer(frames);
                heard += frames as u64;
            }
        }
        Ok(heard)
    }

    /// Connects to FFmpeg, then sends what plays (and silence for the gaps) until stopped or FFmpeg goes. An
    /// output that goes away (an HDMI screen switched off, a USB output unplugged) does not end it: silence goes
    /// on by the clock and the output (`id`) is opened again every `REOPEN`, as the end of this sound would end the
    /// whole recording and stream.
    fn run(id: &str, first: Opened, port: u16, stop: &AtomicBool, mute: &AtomicBool, level: &super::super::level::Level) {
        let began = Instant::now();
        let mut out = loop {
            if stop.load(Ordering::Relaxed) { return }
            match std::net::TcpStream::connect(("127.0.0.1", port)) {
                Ok(s) => break s,
                Err(_) if began.elapsed() < CONNECT_FOR => std::thread::sleep(Duration::from_millis(50)),
                Err(e) => { eprintln!("pc sound: FFmpeg did not listen: {e}"); return }
            }
        };
        let _ = out.set_nodelay(true);
        // FFmpeg was told this format: an output opened again in another one is not used (its sound would come out
        // as noise or at the wrong speed), silence goes out instead.
        let format = first.format;
        let frame = format.frame_bytes();
        let mut opened = Some(first);
        // SAFETY: the client was initialised for this capture.
        if let Some(Err(e)) = opened.as_ref().map(|o| unsafe { o.client.Start() }) { eprintln!("pc sound: could not start: {e}"); opened = None }
        let mut next_try = Instant::now() + REOPEN;
        // Said once each time the output is lost, not every try.
        let mut told = opened.is_none();
        let t0 = Instant::now();
        let mut written: u64 = 0;
        let mut buf: Vec<u8> = Vec::with_capacity(48_000 * frame / 10);
        while !stop.load(Ordering::Relaxed) {
            buf.clear();
            let mut heard = 0u64;
            // SAFETY: opened and started on this thread.
            if let Some(Err(e)) = opened.as_ref().map(|o| unsafe { read(o, frame, &mut buf).map(|n| heard = n) }) {
                eprintln!("pc sound: the output was lost ({e}); silence until it is back");
                // SAFETY: as `Start`.
                if let Some(o) = opened.take() { let _ = unsafe { o.client.Stop() }; }
                // What came before the error is not counted: left out, so the count stays true to what is sent.
                buf.clear();
                next_try = Instant::now() + REOPEN;
                told = true;
            }
            if opened.is_none() && Instant::now() >= next_try {
                next_try = Instant::now() + REOPEN;
                // SAFETY: COM is set up on this thread (`start`).
                match unsafe { open(id) } {
                    // SAFETY: as `Start` above.
                    Ok(o) if o.format == format => match unsafe { o.client.Start() } {
                        Ok(()) => { eprintln!("pc sound: the output is back"); opened = Some(o); told = false }
                        Err(e) => if !told { eprintln!("pc sound: could not start: {e}"); told = true },
                    },
                    Ok(o) => if !told { eprintln!("pc sound: the output is back in another format ({:?}, the stream has {format:?}); silence instead", o.format); told = true },
                    Err(e) => if !told { eprintln!("pc sound: the output cannot be opened ({e}); tried again"); told = true },
                }
            }
            written += heard;
            // While the output plays: held to the clock a frame at a time, as a sound card running a little fast
            // would otherwise put the PC's sound later and later behind the picture (`board_feed::drift_step`).
            if heard > 0 {
                let step = super::super::board_feed::drift_step(t0.elapsed(), written, format.rate);
                written = written.saturating_add_signed(super::super::board_feed::keep_step(&mut buf, frame, step));
            }
            let gap = silence_needed(t0.elapsed(), written, format.rate);
            buf.resize(buf.len() + gap as usize * frame, 0);
            written += gap;
            let muted = mute.load(Ordering::Relaxed);
            if muted { buf.fill(0) }
            level.hear(if muted { 0 } else { super::peak(&format, &buf) });
            if !buf.is_empty() && out.write_all(&buf).is_err() { break }
            std::thread::sleep(LOOK_EVERY);
        }
        // SAFETY: as `Start`.
        if let Some(o) = opened { let _ = unsafe { o.client.Stop() }; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_peak_is_read_in_either_sample_format() {
        let f32le = Format { samples: "f32le", ..Format { samples: "s16le", rate: 48_000, channels: 2 } };
        let bytes: Vec<u8> = [0.25f32, -0.5, 0.1].iter().flat_map(|v| v.to_le_bytes()).collect();
        assert_eq!(peak(&f32le, &bytes), 16_383);
        let s16 = Format { samples: "s16le", rate: 48_000, channels: 2 };
        let bytes: Vec<u8> = [100i16, -3000, 20].iter().flat_map(|v| v.to_le_bytes()).collect();
        assert_eq!(peak(&s16, &bytes), 3000);
    }

    #[test]
    fn silence_fills_the_gaps_by_the_clock() {
        let ms = Duration::from_millis;
        // Sound has come as it should: nothing to put in.
        assert_eq!(silence_needed(ms(1000), 48_000, 48_000), 0);
        assert_eq!(silence_needed(ms(1050), 48_000, 48_000), 0, "less than 60 ms behind");
        // Nothing has played for a second: all but the last 10 ms is filled.
        assert_eq!(silence_needed(ms(1000), 0, 48_000), 48_000 - 480);
        assert_eq!(silence_needed(ms(500), 1_000_000, 48_000), 0, "ahead of the clock");
    }

    /// An hour of a sound card 100 parts in a million fast, playing all the time, as the Windows capture holds it:
    /// a frame left out now and then keeps it with the clock (left alone it would end 360 ms late).
    #[test]
    fn a_fast_sound_card_is_held_to_the_clock() {
        use super::super::board_feed::{drift_step, keep_step};
        let rate = 48_000u32;
        let (mut written, mut taken) = (0u64, 0u64);
        for tick in 1..=360_000u64 {
            let t = Duration::from_millis(tick * 10);
            let made = (t.as_secs_f64() * f64::from(rate) * (1.0 + 100.0 / 1e6)) as u64;
            let heard = made - taken;
            taken = made;
            let mut buf = vec![0u8; heard as usize * 8];
            written += heard;
            if heard > 0 { written = written.saturating_add_signed(keep_step(&mut buf, 8, drift_step(t, written, rate))) }
            written += silence_needed(t, written, rate);
        }
        let ahead_ms = (written as f64 - 3600.0 * f64::from(rate)) / f64::from(rate) * 1000.0;
        assert!(ahead_ms < 60.0, "{ahead_ms:.0} ms ahead of the clock");
    }

    #[test]
    fn the_feed_and_the_device() {
        let f = Feed { format: Format { samples: "f32le", rate: 48_000, channels: 2 }, port: 40500 };
        assert_eq!(f.input_args().join(" "), "-f f32le -ar 48000 -ac 2 -thread_queue_size 1024 -i tcp://127.0.0.1:40500?listen=1");
        assert_eq!(f.format.frame_bytes(), 8);
        assert_eq!(Format { samples: "s16le", rate: 44_100, channels: 6 }.frame_bytes(), 12);
        assert_eq!(device_id("wasapi/{0.0.0.00000000}.{abc}"), "{0.0.0.00000000}.{abc}");
        assert_eq!((device_id(""), device_id("auto")), ("", ""));
    }

    #[test]
    fn a_mac_hears_itself_from_macos_14_2_and_its_sound_is_made_stereo() {
        for (v, ok) in [("14.2", true), ("14.2.1", true), ("15.0", true), ("26.1", true), ("14.1.2", false), ("13.6", false), ("", false), ("x", false)] {
            assert_eq!(mac_tap_works(v), ok, "{v}");
        }
        let floats = |b: &[u8]| b.chunks_exact(4).map(|x| f32::from_le_bytes([x[0], x[1], x[2], x[3]])).collect::<Vec<_>>();
        assert_eq!(floats(&to_stereo(&[(2, &[0.1, 0.2, 0.3, 0.4])])), [0.1, 0.2, 0.3, 0.4], "interleaved stereo as it is");
        assert_eq!(floats(&to_stereo(&[(1, &[0.5, -0.5])])), [0.5, 0.5, -0.5, -0.5], "mono on both sides");
        assert_eq!(floats(&to_stereo(&[(1, &[0.1, 0.3]), (1, &[0.2, 0.4])])), [0.1, 0.2, 0.3, 0.4], "a buffer per side");
        assert_eq!(floats(&to_stereo(&[(4, &[0.1, 0.2, 0.9, 0.9])])), [0.1, 0.2], "the first two of more");
        assert!(to_stereo(&[]).is_empty());
    }

    #[test]
    fn linux_hears_an_output_through_its_monitor() {
        assert_eq!(monitor_of("pipewire/alsa_output.pci-0000_00_1f.3.analog-stereo"), "alsa_output.pci-0000_00_1f.3.analog-stereo.monitor");
        assert_eq!(monitor_of("pulse/alsa_output.usb-Behringer.analog-stereo"), "alsa_output.usb-Behringer.analog-stereo.monitor");
        assert_eq!(monitor_of("pulse/x.monitor"), "x.monitor");
        // The default output, or one named another way (ALSA, JACK): the default output's monitor.
        for other in ["", "pulse/", "alsa/hw:CARD=PCH,DEV=0", "jack"] { assert_eq!(monitor_of(other), "@DEFAULT_MONITOR@", "{other}") }
    }

    /// Diagnosis by hand: the loudest sample captured from output `RP_PC_SOUND` (empty: the default) while FFplay
    /// plays a tone. `cargo test captured_peak -- --ignored --nocapture`.
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn captured_peak_while_a_tone_plays() {
        let device = std::env::var("RP_PC_SOUND").unwrap_or_default();
        let mut c = start(Path::new("ffmpeg"), &device, Default::default()).expect("capture starts");
        let f = c.feed.format;
        let listener = std::net::TcpListener::bind(("127.0.0.1", c.feed.port)).unwrap();
        let (mut conn, _) = listener.accept().unwrap();
        conn.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let ffplay = std::env::var("RP_FFPLAY").unwrap_or_else(|_| "ffplay".into());
        let mut tone = std::process::Command::new(ffplay).args(["-hide_banner", "-loglevel", "error", "-nodisp", "-autoexit", "-f", "lavfi",
            "-i", "sine=frequency=1000:duration=2,volume=0.1"]).spawn().expect("ffplay");
        let t = std::time::Instant::now();
        let mut bytes = vec![];
        let mut b = vec![0u8; 65536];
        while t.elapsed() < Duration::from_secs(4) {
            use std::io::Read;
            match conn.read(&mut b) { Ok(0) | Err(_) => break, Ok(n) => bytes.extend_from_slice(&b[..n]) }
        }
        let _ = tone.wait();
        c.stop();
        let peak = if f.samples == "f32le" {
            bytes.chunks_exact(4).map(|x| f32::from_le_bytes([x[0], x[1], x[2], x[3]]).abs()).fold(0.0f32, f32::max)
        } else {
            bytes.chunks_exact(2).map(|x| (i16::from_le_bytes([x[0], x[1]]) as f32 / 32768.0).abs()).fold(0.0f32, f32::max)
        };
        println!("REAL device {device:?} {f:?}: {} s captured, peak {peak:.4}", bytes.len() / f.frame_bytes() / f.rate as usize);
    }

    /// The real thing on this computer: the default output is captured for two seconds while FFmpeg reads it.
    /// Nothing needs to play: silence must still come at the clock's pace.
    #[cfg(windows)]
    #[test]
    fn the_default_output_is_captured_at_the_clocks_pace() {
        let Ok(mut c) = start(Path::new("ffmpeg"), "", Default::default()) else { return eprintln!("no sound output here: skipped") };
        let f = c.feed.format;
        assert!(f.rate >= 8000 && f.channels >= 1, "{f:?}");
        let listener = std::net::TcpListener::bind(("127.0.0.1", c.feed.port)).expect("the port is free for the test to listen on");
        let (mut conn, _) = listener.accept().unwrap();
        conn.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let t = std::time::Instant::now();
        let mut got = 0usize;
        let mut b = vec![0u8; 65536];
        while t.elapsed() < Duration::from_secs(2) {
            use std::io::Read;
            match conn.read(&mut b) { Ok(0) | Err(_) => break, Ok(n) => got += n }
        }
        c.stop();
        let secs = got as f64 / (f.rate as f64 * f.frame_bytes() as f64);
        assert!((1.7..2.3).contains(&secs), "{secs:.2} s of sound in 2 s ({f:?})");
    }
}
