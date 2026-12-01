//! N31: the network extras, every one off until turned on: a password for the phone remote (asked when a phone
//! pairs), the stage screen on a phone or tablet (`stage_view`, read only, password optional) and a plain-text
//! TCP control for other gear (`tcp`, see `docs/tcp-control.md`). Passwords are kept only as hashes (`password`).
pub mod actions;
pub mod guest;
pub mod https;
pub mod phone_camera;
pub mod websocket;
pub mod password;
pub mod stage_view;
pub mod phone_mic;
pub mod phone_link;
pub mod live_anim;
pub mod slide_pictures;
pub mod tcp;
#[path = "../strings/network.rs"]
pub mod strings;

use axum::http::{HeaderMap, header};
use serde::{Deserialize, Serialize};
use crate::app::App;
use std::{collections::HashMap, net::IpAddr, sync::{Mutex, atomic::{AtomicBool, Ordering}}, time::{Duration, Instant}};

/// The request comes from a page of this app (or from no page): over http, or the secure pages (`https`), which
/// the phone's camera and microphone need. A page elsewhere may not act with this phone's sign-in.
pub(crate) fn same_origin(headers: &HeaderMap) -> bool {
    let host = headers.get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or("");
    headers.get(header::ORIGIN).and_then(|h| h.to_str().ok()).is_none_or(|o| o == format!("http://{host}") || o == format!("https://{host}"))
}

/// The value of the cookie `name` (`rp_session`, `rp_stage`), if the request carries it.
pub(crate) fn cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    headers.get_all(header::COOKIE).iter().filter_map(|v| v.to_str().ok()).flat_map(|v| v.split(';'))
        .find_map(|c| c.trim().strip_prefix(name)?.strip_prefix('=').map(str::to_string))
}

/// The request's body is JSON, by its content type.
pub(crate) fn is_json(headers: &HeaderMap) -> bool {
    headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).is_some_and(|v| v.starts_with("application/json"))
}

/// The TCP control's port when none is set.
pub const TCP_PORT: u16 = 4319;

/// `Settings.network`. Old data (and data this version can't read) loads as all off.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct NetworkSettings {
    /// A hash (`password::hash`): a phone must type this password to pair.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remote_password: Option<String>,
    /// The stage screen at `/stage-view` for phones and tablets.
    pub stage_view: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage_password: Option<String>,
    /// The TCP control on `tcp_port`.
    pub tcp: bool,
    pub tcp_port: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tcp_password: Option<String>,
}

impl Default for NetworkSettings {
    fn default() -> Self {
        NetworkSettings { remote_password: None, stage_view: false, stage_password: None, tcp: false, tcp_port: TCP_PORT, tcp_password: None }
    }
}

/// What the network extras keep while the app runs (`App::net`): stage view sign-ins, the TCP listener and the
/// last password try from each address.
#[derive(Default)]
pub struct NetState {
    /// The service's items as the phones list them, as JSON text, with what it was made from: the data's revision
    /// and the language (`server::remote_items`). Every phone shows the same list, so it is made once and shared.
    pub(crate) remote_items: Mutex<Option<((u64, String, u64), std::sync::Arc<str>)>>,
    /// Hashes of the stage view's sign-in cookies, with when each was made. Cleared when its password changes.
    pub(crate) stage_tokens: Mutex<Vec<(String, Instant)>>,
    pub(crate) tcp: Mutex<Option<tcp::Running>>,
    pub(crate) tries: Mutex<HashMap<IpAddr, Instant>>,
    /// The port the phone pages are served on over https (`https`, for the phone camera), once they are.
    pub(crate) https: Mutex<Option<u16>>,
    /// Why the https server is not running, once it tried (`phone_link::Health`).
    pub(crate) https_problem: Mutex<Option<String>>,
    /// The one-time codes Settings shows for the phone camera and microphone (`phone_link`), and what each page last
    /// heard from a phone.
    pub(crate) links: Mutex<[Option<phone_link::Link>; 2]>,
    pub(crate) seen: Mutex<[Option<phone_link::Seen>; 2]>,
    /// Stage view event streams open now, by address (`stage_view::events`).
    pub(crate) stage_streams: Mutex<HashMap<IpAddr, usize>>,
    /// The phone whose sound the stream takes now, and when it last sent (`phone_mic`): one at a time.
    pub(crate) mic_sender: Mutex<Option<(String, Instant)>>,
    /// Set by `follow_lan`: the network address is looked up again now and then instead of kept from start.
    lan_follows: AtomicBool,
    /// The remote's address as last looked up, and when (`lan_url`).
    lan: Mutex<Option<(Instant, Option<String>)>>,
}

impl NetState {
    /// One password try a second from each address. False = too fast.
    pub(crate) fn may_try(&self, ip: IpAddr) -> bool {
        let mut t = self.tries.lock().unwrap();
        let now = Instant::now();
        if t.get(&ip).is_some_and(|at| now.duration_since(*at).as_millis() < 1000) { return false }
        // Many addresses: only the recent ones matter. Clearing them all let a guesser with 257 addresses wipe out
        // its own waits.
        if t.len() > 256 { t.retain(|_, at| now.duration_since(*at).as_millis() < 1000) }
        t.insert(ip, now);
        true
    }
}

/// How long a looked-up network address is used before it is looked up again.
const LAN_FRESH: Duration = Duration::from_secs(5);

/// From now on `lan_url` looks the computer's network address up again every few seconds, instead of keeping the
/// one it had when the app started: the app may start before the Wi-Fi is up, or the router may hand out another
/// address mid-morning, and the phones' QR codes and addresses must follow. The app calls it once at start.
pub fn follow_lan(app: &App) { app.net.lan_follows.store(true, Ordering::Relaxed) }

/// The remote's address as phones reach it (`http://192.168.1.20:4318/remote`), None while this computer is on no
/// network. Until `follow_lan` is called (in tests), the address the app was made with.
pub fn lan_url(app: &App) -> Option<String> {
    if !app.net.lan_follows.load(Ordering::Relaxed) { return app.lan_url.clone() }
    let mut lan = app.net.lan.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((at, url)) = lan.as_ref() && at.elapsed() < LAN_FRESH { return url.clone() }
    // Quick: no packet is sent, the computer only picks the address it would send from.
    let url = https::lan_ip().map(|ip| format!("http://{ip}:{}/remote", app.port));
    *lan = Some((Instant::now(), url.clone()));
    url
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_and_bad_settings_load_with_everything_off() {
        use crate::model::Settings;
        let old: Settings = serde_json::from_str(r#"{"lines_per_slide":3}"#).unwrap();
        assert_eq!(old.network, NetworkSettings::default());
        assert!(!old.network.stage_view && !old.network.tcp && old.network.remote_password.is_none());
        let bad: Settings = serde_json::from_str(r#"{"lines_per_slide":3,"network":{"tcp":"yes"}}"#).unwrap();
        assert_eq!((bad.network, bad.lines_per_slide), (NetworkSettings::default(), 3));
        let v = serde_json::to_value(NetworkSettings::default()).unwrap();
        assert_eq!(v, serde_json::json!({ "stage_view": false, "tcp": false, "tcp_port": 4319 }), "no password keys when there is none");
    }

    #[test]
    fn one_try_a_second_from_each_address() {
        let s = NetState::default();
        let (a, b): (IpAddr, IpAddr) = ("192.168.1.2".parse().unwrap(), "192.168.1.3".parse().unwrap());
        assert!(s.may_try(a));
        assert!(!s.may_try(a));
        assert!(s.may_try(b));
    }

    /// S27: many other addresses trying do not wipe out one address's wait.
    #[test]
    fn many_addresses_do_not_wipe_out_a_wait() {
        let s = NetState::default();
        let guesser: IpAddr = "10.0.0.1".parse().unwrap();
        assert!(s.may_try(guesser));
        for i in 0..300u32 { s.may_try(IpAddr::from((0x0a01_0000u32 + i).to_be_bytes())); }
        assert!(!s.may_try(guesser), "still within its second");
    }

    /// B25: tests (and an app not told to follow the network) keep the address the app was made with.
    #[test]
    fn the_address_is_the_one_the_app_was_made_with_until_it_follows_the_network() {
        let app = crate::app::test_app();
        assert_eq!(lan_url(&app), app.lan_url);
        follow_lan(&app);
        let first = lan_url(&app);
        assert!(first.as_deref().is_none_or(|u| u.starts_with("http://") && u.ends_with(&format!(":{}/remote", app.port))), "{first:?}");
        assert_eq!(lan_url(&app), first, "looked up again only every few seconds");
    }
}
