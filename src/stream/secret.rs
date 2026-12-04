//! Stream addresses that can hold a secret (S32): a custom server's address (an SRT `streamid` or `passphrase`, a
//! key pasted into an RTMP address, `rtmp://user:password@host`) and YouTube's captions address. Whoever reads one
//! can send to the church's stream, so they are not written to `data.json` or a backup as they are.
//!
//! On Windows they are written sealed for the signed-in user (DPAPI, the same protection Windows gives saved
//! passwords): `"sealed:"` and the sealed bytes in hex. Only that user on that computer can open them again. In
//! memory, in Settings and in everything the app sends between its own parts they stay as typed: only writing a
//! file seals (`saving`). Data copied to another computer opens with those addresses empty, and the operator is
//! asked to type them again (`reading`, `lost_note`). An older `data.json` with them as typed still opens; the next
//! save seals them.
//!
//! macOS and Linux have no such sealing the app can use without asking for a password, so there they are still
//! written as typed (as before).
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Mutex;

/// What a sealed value starts with in the saved data.
pub const SEALED: &str = "sealed:";

thread_local! {
    /// Set while this thread writes a file (`saving`).
    static SAVING: Cell<bool> = const { Cell::new(false) };
    /// Sealed values this thread could not open, and values it found as typed, since `reading` began.
    static LOST: Cell<u32> = const { Cell::new(0) };
    static PLAIN: Cell<u32> = const { Cell::new(0) };
}

/// Runs `f`, which writes data to a file: the addresses in it are sealed where this computer can seal them.
pub fn saving<R>(f: impl FnOnce() -> R) -> R {
    /// Puts the flag back even when `f` panics, so nothing else on this thread is ever sealed by mistake.
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) { SAVING.with(|s| s.set(self.0)) }
    }
    let _back = Back(SAVING.with(|s| s.replace(true)));
    f()
}

/// What `reading` found.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Read {
    /// Sealed addresses this computer could not open (the data came from another computer): they read as empty.
    pub lost: u32,
    /// Addresses saved as typed, by an older version: the next save seals them.
    pub plain: u32,
}

/// Runs `f`, which reads data from a file, and says what it found.
pub fn reading<R>(f: impl FnOnce() -> R) -> (R, Read) {
    let before = (LOST.with(Cell::get), PLAIN.with(Cell::get));
    let r = f();
    let read = Read { lost: LOST.with(Cell::get).wrapping_sub(before.0), plain: PLAIN.with(Cell::get).wrapping_sub(before.1) };
    (r, read)
}

/// What the operator is told when addresses could not be opened on this computer.
pub fn lost_note() -> String {
    crate::tr!("Some livestream addresses were saved on another computer and could not be read here. Type them again in Settings → Livestream.")
}

/// Whether this computer seals addresses when saving.
pub fn can_seal() -> bool { cfg!(windows) }

/// Sealed and opened values, both ways, so the same address is written the same way every time (a backup of
/// unchanged data stays byte for byte the same as `data.json`) and is sealed or opened once.
static KNOWN: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

fn known(key: &str) -> Option<String> { KNOWN.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(key).cloned()) }

fn remember(plain: &str, sealed: &str) {
    let mut k = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    let m = k.get_or_insert_with(HashMap::new);
    // A few addresses at most; a long-running app that changes them often still never keeps many.
    if m.len() > 256 { m.clear() }
    m.insert(format!("p{plain}"), sealed.to_string());
    m.insert(format!("s{sealed}"), plain.to_string());
}

/// `plain` as it is written to a file: sealed where this computer can, else as typed.
pub fn seal(plain: &str) -> String {
    if plain.is_empty() || !can_seal() { return plain.to_string() }
    if let Some(s) = known(&format!("p{plain}")) { return s }
    match platform::protect(plain.as_bytes()) {
        Some(bytes) => {
            let sealed = format!("{SEALED}{}", hex(&bytes));
            remember(plain, &sealed);
            sealed
        }
        // Sealing failed (it never should): kept as typed rather than lost.
        None => plain.to_string(),
    }
}

/// A value read from a file: opened when sealed; `None` when it was sealed and cannot be opened here.
pub fn open(saved: &str) -> Option<String> {
    let Some(rest) = saved.strip_prefix(SEALED) else { return Some(saved.to_string()) };
    if let Some(p) = known(&format!("s{saved}")) { return Some(p) }
    let plain = String::from_utf8(platform::unprotect(&unhex(rest)?)?).ok()?;
    remember(&plain, saved);
    Some(plain)
}

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

fn unhex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 || !s.is_ascii() { return None }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

/// For `#[serde(with = "crate::stream::secret")]` on a `String` field.
pub fn serialize<S: serde::Serializer>(v: &str, s: S) -> Result<S::Ok, S::Error> {
    if SAVING.with(Cell::get) { s.serialize_str(&seal(v)) } else { s.serialize_str(v) }
}

/// For `#[serde(with = "crate::stream::secret")]`: opens a sealed value; one that cannot be opened reads as empty.
pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let saved = <String as serde::Deserialize>::deserialize(d)?;
    if saved.is_empty() { return Ok(saved) }
    if !saved.starts_with(SEALED) {
        PLAIN.with(|c| c.set(c.get().wrapping_add(1)));
        return Ok(saved);
    }
    Ok(open(&saved).unwrap_or_else(|| {
        LOST.with(|c| c.set(c.get().wrapping_add(1)));
        String::new()
    }))
}

#[cfg(windows)]
mod platform {
    use std::ffi::c_void;

    #[repr(C)]
    struct Blob { len: u32, data: *mut u8 }

    const CRYPTPROTECT_UI_FORBIDDEN: u32 = 1;

    #[link(name = "crypt32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn CryptProtectData(input: *const Blob, description: *const u16, entropy: *const Blob, reserved: *const c_void, prompt: *const c_void, flags: u32, out: *mut Blob) -> i32;
        fn CryptUnprotectData(input: *const Blob, description: *mut *mut u16, entropy: *const Blob, reserved: *const c_void, prompt: *const c_void, flags: u32, out: *mut Blob) -> i32;
    }

    /// Takes the bytes Windows gave back, and frees them.
    ///
    /// SAFETY: `out` was filled by a successful CryptProtectData or CryptUnprotectData call.
    unsafe fn take(out: Blob) -> Vec<u8> {
        if out.data.is_null() { return vec![] }
        // SAFETY: Windows gave `len` bytes at `data`, freed with LocalFree once copied.
        unsafe {
            let v = std::slice::from_raw_parts(out.data, out.len as usize).to_vec();
            windows_sys::Win32::Foundation::LocalFree(out.data.cast());
            v
        }
    }

    pub fn protect(plain: &[u8]) -> Option<Vec<u8>> {
        let input = Blob { len: u32::try_from(plain.len()).ok()?, data: plain.as_ptr().cast_mut() };
        let mut out = Blob { len: 0, data: std::ptr::null_mut() };
        // SAFETY: `input` points at `plain`, which outlives the call and is only read; Windows fills `out`.
        let ok = unsafe { CryptProtectData(&input, std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out) };
        // SAFETY: the call succeeded, so `out` is Windows' own buffer.
        (ok != 0).then(|| unsafe { take(out) })
    }

    pub fn unprotect(sealed: &[u8]) -> Option<Vec<u8>> {
        let input = Blob { len: u32::try_from(sealed.len()).ok()?, data: sealed.as_ptr().cast_mut() };
        let mut out = Blob { len: 0, data: std::ptr::null_mut() };
        // SAFETY: as in `protect`; no description is asked for.
        let ok = unsafe { CryptUnprotectData(&input, std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out) };
        // SAFETY: the call succeeded, so `out` is Windows' own buffer.
        (ok != 0).then(|| unsafe { take(out) })
    }
}

#[cfg(not(windows))]
mod platform {
    /// Nothing seals here (see the module's note).
    pub fn protect(_: &[u8]) -> Option<Vec<u8>> { None }
    /// A value sealed on a Windows computer cannot be opened here.
    pub fn unprotect(_: &[u8]) -> Option<Vec<u8>> { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize, Debug, PartialEq, Default)]
    #[serde(default)]
    struct Held { #[serde(with = "super")] url: String, other: String }

    const URL: &str = "srt://ingest.example.org:9000?streamid=abc123&passphrase=very-secret";

    #[test]
    fn only_a_file_write_seals_and_reading_opens_it() {
        let held = Held { url: URL.into(), other: "plain".into() };
        // Between the app's own parts: as typed.
        assert!(serde_json::to_string(&held).unwrap().contains(URL));
        let written = saving(|| serde_json::to_string(&held).unwrap());
        assert_eq!(written.contains(URL), !can_seal(), "{written}");
        assert!(!written.contains("very-secret") || !can_seal());
        assert!(written.contains("plain"));
        let (back, read) = reading(|| serde_json::from_str::<Held>(&written).unwrap());
        assert_eq!(back, held, "Settings shows the address as typed");
        assert_eq!(read, Read { lost: 0, plain: u32::from(!can_seal()) });
        // The same address is written the same way each time, so an unchanged backup stays the same.
        assert_eq!(saving(|| serde_json::to_string(&held).unwrap()), written);
        // Empty stays empty.
        assert_eq!(saving(|| serde_json::to_string(&Held::default()).unwrap()), r#"{"url":"","other":""}"#);
    }

    #[test]
    fn an_address_saved_as_typed_still_opens() {
        let (back, read) = reading(|| serde_json::from_str::<Held>(&format!(r#"{{"url":"{URL}"}}"#)).unwrap());
        assert_eq!(back.url, URL);
        assert_eq!(read, Read { lost: 0, plain: 1 });
    }

    #[test]
    fn a_value_sealed_elsewhere_reads_as_empty_and_is_counted() {
        // Sealed by another user or computer (here: bytes no computer sealed), or damaged: never a crash.
        for saved in [format!("{SEALED}00112233445566778899"), format!("{SEALED}not hex"), SEALED.to_string()] {
            let (back, read) = reading(|| serde_json::from_str::<Held>(&format!(r#"{{"url":"{saved}"}}"#)).unwrap());
            assert_eq!(back.url, "", "{saved}");
            assert_eq!(read, Read { lost: 1, plain: 0 });
        }
        assert!(lost_note().contains("Type them again"));
    }

    #[cfg(windows)]
    #[test]
    fn windows_seals_with_the_users_own_protection() {
        let sealed = seal(URL);
        assert!(sealed.starts_with(SEALED) && !sealed.contains("streamid"));
        assert_eq!(platform::unprotect(&unhex(&sealed[SEALED.len()..]).unwrap()).as_deref(), Some(URL.as_bytes()));
        assert_eq!(open(&sealed).as_deref(), Some(URL));
    }
}
