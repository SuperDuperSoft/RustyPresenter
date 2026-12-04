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
//! A sealed address this computer cannot open is not thrown away: while it is still empty here, saving writes it
//! back as it was (`loading`, `slot`), so a portable copy or a synced data folder used on two computers keeps the
//! address the other computer saved. Typing an address here replaces it.
//!
//! macOS and Linux have no such sealing the app can use without asking for a password, so there they are still
//! written as typed (as before).
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// What a sealed value starts with in the saved data.
pub const SEALED: &str = "sealed:";

thread_local! {
    /// Set while this thread writes a file (`saving`): the data folder it belongs to.
    static SAVING: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    /// Set while this thread reads the data a folder then uses (`loading`): the sealed values it could not open,
    /// by slot.
    static LOADING: RefCell<Option<HashMap<String, String>>> = const { RefCell::new(None) };
    /// Set while this thread reads data only to look at it (`ignoring`): nothing is counted or kept.
    static IGNORING: Cell<bool> = const { Cell::new(false) };
    /// Whose address comes next (`slot`): its destination's id, or "captions", inside `SCOPE`.
    static SLOT: RefCell<Option<String>> = const { RefCell::new(None) };
    /// A saved livestream setup being written or read ("setup Wedding/"; `setup_prefs`), else empty: a setup holds
    /// its own copy of the destinations and captions, under the same ids.
    static SCOPE: RefCell<String> = const { RefCell::new(String::new()) };
    /// The name of the setup whose settings come next (`setup_name`).
    static NEXT_SCOPE: RefCell<Option<String>> = const { RefCell::new(None) };
    /// Sealed values this thread could not open, and values it found as typed, since `reading` began.
    static LOST: Cell<u32> = const { Cell::new(0) };
    static PLAIN: Cell<u32> = const { Cell::new(0) };
}

/// Runs `f`, which writes the data of the folder `root` to a file: the addresses in it are sealed where this
/// computer can seal them, and one sealed elsewhere that is still empty here is written back as it was.
pub fn saving<R>(root: &Path, f: impl FnOnce() -> R) -> R {
    /// Puts the flag back even when `f` panics, so nothing else on this thread is ever sealed by mistake.
    struct Back(Option<PathBuf>);
    impl Drop for Back {
        fn drop(&mut self) { SAVING.with(|s| *s.borrow_mut() = self.0.take()) }
    }
    let _back = Back(SAVING.with(|s| s.borrow_mut().replace(root.to_path_buf())));
    f()
}

/// Sealed addresses this computer could not open, by data folder and slot (`loading`).
static ELSEWHERE: Mutex<Option<HashMap<(PathBuf, String), String>>> = Mutex::new(None);

fn elsewhere<R>(f: impl FnOnce(&mut HashMap<(PathBuf, String), String>) -> R) -> R {
    f(ELSEWHERE.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new))
}

/// Runs `f`, which reads the data the folder `root` uses from now on (a load or a restore). When it reads, the
/// sealed addresses it could not open are kept for that folder in place of the ones kept before, so saving writes
/// them back while they are still empty.
pub fn loading<T, E>(root: &Path, f: impl FnOnce() -> Result<T, E>) -> Result<T, E> {
    struct Back(Option<HashMap<String, String>>);
    impl Drop for Back {
        fn drop(&mut self) { LOADING.with(|l| *l.borrow_mut() = self.0.take()) }
    }
    let back = Back(LOADING.with(|l| l.borrow_mut().replace(HashMap::new())));
    let r = f();
    let found = LOADING.with(|l| l.borrow_mut().take()).unwrap_or_default();
    drop(back);
    if r.is_ok() {
        elsewhere(|all| {
            all.retain(|(folder, _), _| folder != root);
            all.extend(found.into_iter().map(|(slot, sealed)| ((root.to_path_buf(), slot), sealed)));
        });
    }
    r
}

/// Runs `f`, which reads data only to look at it (a backup's song count): what it finds is neither counted for
/// `reading` nor kept for saving.
pub fn ignoring<R>(f: impl FnOnce() -> R) -> R {
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) { IGNORING.with(|i| i.set(self.0)) }
    }
    let _back = Back(IGNORING.with(|i| i.replace(true)));
    f()
}

fn scoped(slot: &str) -> String { SCOPE.with(|s| format!("{}{slot}", s.borrow())) }

fn set_slot(slot: &str) { let slot = scoped(slot); SLOT.with(|s| *s.borrow_mut() = Some(slot)) }

/// For `#[serde(with = "crate::stream::secret::setup_name")]` on a saved setup's name, written just before its
/// settings (`setup_prefs`).
pub mod setup_name {
    pub fn serialize<S: serde::Serializer>(name: &str, s: S) -> Result<S::Ok, S::Error> {
        super::NEXT_SCOPE.with(|n| *n.borrow_mut() = Some(name.to_string()));
        s.serialize_str(name)
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
        let name = <String as serde::Deserialize>::deserialize(d)?;
        super::NEXT_SCOPE.with(|n| *n.borrow_mut() = Some(name.clone()));
        Ok(name)
    }
}

/// For `#[serde(with = "crate::stream::secret::setup_prefs")]` on a saved setup's settings: the addresses in them
/// are kept apart from the main ones of the same destinations.
pub mod setup_prefs {
    struct Scoped(String);
    impl Drop for Scoped {
        fn drop(&mut self) { super::SCOPE.with(|s| *s.borrow_mut() = std::mem::take(&mut self.0)) }
    }

    fn enter() -> Scoped {
        let name = super::NEXT_SCOPE.with(|n| n.borrow_mut().take()).unwrap_or_default();
        Scoped(super::SCOPE.with(|s| {
            let mut s = s.borrow_mut();
            let outer = s.clone();
            *s = format!("{outer}setup {name}/");
            outer
        }))
    }

    pub fn serialize<T: serde::Serialize, S: serde::Serializer>(v: &T, s: S) -> Result<S::Ok, S::Error> {
        let _scope = enter();
        v.serialize(s)
    }

    pub fn deserialize<'de, T: serde::Deserialize<'de>, D: serde::Deserializer<'de>>(d: D) -> Result<T, D::Error> {
        let _scope = enter();
        T::deserialize(d)
    }
}

/// For `#[serde(with = "crate::stream::secret::slot")]` on the id written just before an address: the address
/// is kept under that id (`loading`).
pub mod slot {
    use uuid::Uuid;

    pub fn serialize<S: serde::Serializer>(id: &Uuid, s: S) -> Result<S::Ok, S::Error> {
        super::set_slot(&id.to_string());
        serde::Serialize::serialize(id, s)
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Uuid, D::Error> {
        let id = <Uuid as serde::Deserialize>::deserialize(d)?;
        super::set_slot(&id.to_string());
        Ok(id)
    }
}

/// For `#[serde(with = "crate::stream::secret::captions")]` on the captions address, which has its own slot.
pub mod captions {
    const SLOT: &str = "captions";

    pub fn serialize<S: serde::Serializer>(v: &str, s: S) -> Result<S::Ok, S::Error> {
        super::set_slot(SLOT);
        super::serialize(v, s)
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
        super::set_slot(SLOT);
        super::deserialize(d)
    }

    /// For `skip_serializing_if`: an empty address is left out, unless one sealed elsewhere is written back.
    pub fn skip(v: &str) -> bool { v.is_empty() && super::kept(&super::scoped(SLOT)).is_none() }
}

/// The sealed value kept for `slot` in the folder being saved, if any.
fn kept(slot: &str) -> Option<String> {
    let root = SAVING.with(|s| s.borrow().clone())?;
    elsewhere(|all| all.get(&(root, slot.to_string())).cloned())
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

/// For `#[serde(with = "crate::stream::secret")]` on a `String` field (after a `slot` id).
pub fn serialize<S: serde::Serializer>(v: &str, s: S) -> Result<S::Ok, S::Error> {
    let slot = SLOT.with(|s| s.borrow_mut().take());
    let Some(root) = SAVING.with(|s| s.borrow().clone()) else { return s.serialize_str(v) };
    let Some(slot) = slot else { return s.serialize_str(&seal(v)) };
    if v.is_empty() {
        // Sealed on another computer and not typed here: written back as it was, so that computer still has it.
        let kept = elsewhere(|all| all.get(&(root, slot)).cloned());
        return s.serialize_str(kept.as_deref().unwrap_or(""));
    }
    // Typed here: this one replaces whatever another computer sealed.
    elsewhere(|all| all.remove(&(root, slot)));
    s.serialize_str(&seal(v))
}

/// For `#[serde(with = "crate::stream::secret")]`: opens a sealed value; one that cannot be opened reads as empty
/// (and is kept, by its slot, while `loading`).
pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    let slot = SLOT.with(|s| s.borrow_mut().take());
    let saved = <String as serde::Deserialize>::deserialize(d)?;
    let counting = !IGNORING.with(Cell::get);
    if saved.is_empty() { return Ok(saved) }
    if !saved.starts_with(SEALED) {
        if counting { PLAIN.with(|c| c.set(c.get().wrapping_add(1))) }
        return Ok(saved);
    }
    Ok(open(&saved).unwrap_or_else(|| {
        if counting {
            LOST.with(|c| c.set(c.get().wrapping_add(1)));
            if let Some(slot) = slot {
                LOADING.with(|l| if let Some(found) = l.borrow_mut().as_mut() { found.insert(slot, saved); });
            }
        }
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
        let written = saving(Path::new("folder"), || serde_json::to_string(&held).unwrap());
        assert_eq!(written.contains(URL), !can_seal(), "{written}");
        assert!(!written.contains("very-secret") || !can_seal());
        assert!(written.contains("plain"));
        let (back, read) = reading(|| serde_json::from_str::<Held>(&written).unwrap());
        assert_eq!(back, held, "Settings shows the address as typed");
        assert_eq!(read, Read { lost: 0, plain: u32::from(!can_seal()) });
        // The same address is written the same way each time, so an unchanged backup stays the same.
        assert_eq!(saving(Path::new("folder"), || serde_json::to_string(&held).unwrap()), written);
        // Empty stays empty.
        assert_eq!(saving(Path::new("folder"), || serde_json::to_string(&Held::default()).unwrap()), r#"{"url":"","other":""}"#);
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

    #[derive(Serialize, Deserialize, Debug, PartialEq, Default)]
    #[serde(default)]
    struct Slotted { #[serde(with = "super::slot")] id: uuid::Uuid, #[serde(with = "super")] url: String }

    /// A portable copy or a synced folder used on two computers: an address the other one sealed is written back
    /// as it was while it is empty here, so neither computer wipes the other's; typing one here replaces it.
    #[test]
    fn a_value_sealed_elsewhere_is_written_back_until_one_is_typed() {
        let root = std::env::temp_dir().join(format!("rp-secret-{}", uuid::Uuid::new_v4()));
        let other = format!("{SEALED}00ff00ff00ff");
        let id = uuid::Uuid::new_v4();
        let file = format!(r#"[{{"id":"{id}","url":"{other}"}},{{"id":"{}","url":""}}]"#, uuid::Uuid::new_v4());
        let (list, read) = reading(|| loading(&root, || serde_json::from_str::<Vec<Slotted>>(&file)));
        let mut list = list.unwrap();
        assert_eq!((list[0].url.as_str(), read.lost), ("", 1), "empty here, and the operator is told");
        // Between the app's own parts it stays empty; written to a file, the other computer's copy comes back.
        assert!(!serde_json::to_string(&list).unwrap().contains(&other));
        let written = saving(&root, || serde_json::to_string(&list).unwrap());
        assert_eq!(written.matches(&other).count(), 1, "{written}");
        assert!(!saving(Path::new("another folder"), || serde_json::to_string(&list).unwrap()).contains(&other), "only for its own folder");
        // Read again (the next start): still kept.
        let again = loading(&root, || serde_json::from_str::<Vec<Slotted>>(&written)).unwrap();
        assert!(saving(&root, || serde_json::to_string(&again).unwrap()).contains(&other));
        // A backup only looked at changes nothing and counts nothing.
        let (_, looked) = reading(|| ignoring(|| serde_json::from_str::<Vec<Slotted>>(&format!(r#"[{{"id":"{id}","url":"{SEALED}0102"}}]"#)).unwrap()));
        assert_eq!(looked, Read::default());
        // Typed here: the new one is written, and the other computer's is let go.
        list[0].url = URL.into();
        let typed = saving(&root, || serde_json::to_string(&list).unwrap());
        assert!(!typed.contains(&other) && (typed.contains(URL) || can_seal()), "{typed}");
        list[0].url.clear();
        assert!(!saving(&root, || serde_json::to_string(&list).unwrap()).contains(&other), "cleared later: stays empty");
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
