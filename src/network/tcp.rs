//! N31: a plain-text TCP control for other gear (a lighting desk, a Stream Deck, a script). One command a line,
//! one answer a line: `OK …` or `ERR …`. Off by default; the port and an optional password are in Settings →
//! Network. The protocol is written up in `docs/tcp-control.md`.
use super::{password, strings as s};
use crate::{app::App, live::{Command, Envelope}};
use std::sync::{Arc, Weak, atomic::{AtomicBool, Ordering}};
use std::time::{Duration, Instant};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

/// The longest command line, and the most connections at once.
pub const MAX_LINE: usize = 1024;
pub const MAX_CONNECTIONS: usize = 8;
/// Wrong passwords before the connection is closed.
const MAX_WRONG: u32 = 3;
/// After a wrong password, how long every connection from that address waits before it may try another.
const WRONG_WAIT: Duration = Duration::from_secs(1);
/// How long a try waits while another from the same address is being checked. A check takes well under a second;
/// one noted longer ago than this is taken as finished (its connection went away mid-check).
const CHECK_WAIT: Duration = Duration::from_secs(3);

/// Where the last password try from an address stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Turn {
    /// Being checked now, since then.
    Checking(Instant),
    /// It was wrong, then.
    Wrong(Instant),
}

/// The last password try from each address. Shared by every connection, so opening more connections does not buy
/// more guesses: tries from one address are checked one after another, and after a wrong one each waits
/// `WRONG_WAIT`. A right password sent on two connections at once is not refused: the second is checked just after
/// the first.
pub type Wrong = Arc<std::sync::Mutex<std::collections::HashMap<std::net::IpAddr, Turn>>>;

/// One open connection, as the listener sees it: when it last sent a line, and whether it gave the password (or
/// none is needed and it sent a line). When all `MAX_CONNECTIONS` are taken, the one quiet longest is closed for the
/// new one, and one that proved itself only when none is left that has not. So dead connections (gear that lost
/// power or Wi-Fi never says goodbye) or ones that only hold a place cannot keep the real gear out until restart.
struct Conn { last: std::sync::Mutex<Instant>, proved: AtomicBool, stop: CancellationToken }

impl Conn {
    fn heard(&self, proved: bool) {
        *self.last.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
        if proved { self.proved.store(true, Ordering::Relaxed) }
    }

    /// The order to close in: one that never proved itself first, then the one quiet longest.
    fn close_order(&self) -> (bool, Instant) { (self.proved.load(Ordering::Relaxed), *self.last.lock().unwrap_or_else(|e| e.into_inner())) }
}

pub const HELP: &str = "OK commands: next, prev, clear [all|slide|media|audio], logo, go <item> [<slide>], status, ping, password <password>, quit";

/// The listener while it runs; dropping it stops the listener and closes every connection.
pub struct Running { pub port: u16, stop: CancellationToken }

impl Drop for Running {
    fn drop(&mut self) { self.stop.cancel() }
}

/// The port the TCP control listens on now, if it does.
pub fn running_port(app: &App) -> Option<u16> { app.net.tcp.lock().unwrap().as_ref().map(|r| r.port) }

/// Start, stop or move the listener to match the settings. Needs a tokio runtime. An error (the port is in use)
/// leaves it stopped.
pub fn sync(app: &Arc<App>) -> Result<(), String> {
    let n = app.data().settings.network.clone();
    let want = n.tcp.then_some(n.tcp_port);
    let mut cur = app.net.tcp.lock().unwrap();
    if cur.as_ref().map(|r| r.port) == want { return Ok(()) }
    *cur = None;
    let Some(port) = want else { return Ok(()) };
    let fail = |e: std::io::Error| s::tcp_failed(port, &e.to_string());
    let std = std::net::TcpListener::bind(("0.0.0.0", port)).map_err(fail)?;
    std.set_nonblocking(true).map_err(fail)?;
    let listener = tokio::net::TcpListener::from_std(std).map_err(fail)?;
    let stop = CancellationToken::new();
    tokio::spawn(accept(Arc::downgrade(app), listener, stop.clone()));
    *cur = Some(Running { port, stop });
    Ok(())
}

async fn accept(app: Weak<App>, listener: tokio::net::TcpListener, stop: CancellationToken) {
    let open: Arc<std::sync::Mutex<Vec<Arc<Conn>>>> = Arc::default();
    let wrong = Wrong::default();
    loop {
        let conn = tokio::select! { _ = stop.cancelled() => return, c = listener.accept() => c };
        let Ok((stream, addr)) = conn else { continue };
        let conn = Arc::new(Conn { last: std::sync::Mutex::new(Instant::now()), proved: AtomicBool::new(false), stop: stop.child_token() });
        {
            let mut open = open.lock().unwrap_or_else(|e| e.into_inner());
            // Full: make room by closing the one quiet longest (see `Conn`) rather than turning the new one away.
            while open.len() >= MAX_CONNECTIONS {
                let Some(i) = (0..open.len()).min_by_key(|&i| open[i].close_order()) else { break };
                open.remove(i).stop.cancel();
            }
            open.push(conn.clone());
        }
        let (app, open, from) = (app.clone(), open.clone(), Some((addr.ip(), wrong.clone())));
        tokio::spawn(async move {
            tokio::select! { _ = conn.stop.cancelled() => {}, _ = serve(app, stream, from, &conn) => {} }
            open.lock().unwrap_or_else(|e| e.into_inner()).retain(|c| !Arc::ptr_eq(c, &conn));
        });
    }
}

async fn serve(app: Weak<App>, stream: tokio::net::TcpStream, from: Option<(std::net::IpAddr, Wrong)>, conn: &Conn) {
    let (r, w) = stream.into_split();
    serve_lines_seen(app, r, w, from, Some(conn)).await;
}

/// What `take_turn` says about a password try.
#[derive(Debug, PartialEq)]
enum TurnIs {
    /// Go ahead: its check began then.
    Yours(Instant),
    /// Another try from the same address is being checked: wait for it.
    Busy,
    /// A try from there was wrong less than `WRONG_WAIT` ago.
    TooSoon,
}

/// Whether a password try from `ip` may go ahead now. The try is noted as it starts, so tries sent on several
/// connections at once are checked one after another, and none is checked before an earlier wrong one is known.
fn take_turn(wrong: &Wrong, ip: std::net::IpAddr) -> TurnIs {
    let mut wrong = wrong.lock().unwrap_or_else(|e| e.into_inner());
    match wrong.get(&ip) {
        Some(Turn::Wrong(at)) if at.elapsed() < WRONG_WAIT => return TurnIs::TooSoon,
        Some(Turn::Checking(at)) if at.elapsed() < CHECK_WAIT => return TurnIs::Busy,
        _ => {}
    }
    // Many addresses (IPv6 hands out plenty): only the recent ones matter. Clearing them all, as before, let a
    // guesser with 257 addresses wipe out its own waits.
    if wrong.len() > 256 {
        wrong.retain(|_, t| match t { Turn::Wrong(at) => at.elapsed() < WRONG_WAIT, Turn::Checking(at) => at.elapsed() < CHECK_WAIT });
    }
    let now = Instant::now();
    wrong.insert(ip, Turn::Checking(now));
    TurnIs::Yours(now)
}

/// Waits while another try from `ip` is being checked, then takes the turn. Gear that opens two connections at once
/// and sends the password on both gets in on both. None: a try from there was wrong just now (or the wait ran long).
async fn wait_turn(wrong: &Wrong, ip: std::net::IpAddr) -> Option<Instant> {
    let since = Instant::now();
    loop {
        match take_turn(wrong, ip) {
            TurnIs::Yours(began) => return Some(began),
            TurnIs::TooSoon => return None,
            TurnIs::Busy if since.elapsed() > CHECK_WAIT => return None,
            TurnIs::Busy => tokio::time::sleep(Duration::from_millis(50)).await,
        }
    }
}

/// Whether `line` gives a password (`password …` or `pass …`).
fn is_password(line: &str) -> bool {
    line.split_whitespace().next().is_some_and(|v| v.eq_ignore_ascii_case("password") || v.eq_ignore_ascii_case("pass"))
}

/// `from`: the address at the other end and the password tries every connection has seen (`Wrong`).
#[cfg(test)]
async fn serve_lines(app: Weak<App>, r: impl AsyncRead + Unpin, w: impl AsyncWrite + Unpin, from: Option<(std::net::IpAddr, Wrong)>) {
    serve_lines_seen(app, r, w, from, None).await
}

/// One connection's lines, telling the listener's `conn` (when there is one) each time a line comes (`Conn`).
async fn serve_lines_seen(app: Weak<App>, r: impl AsyncRead + Unpin, mut w: impl AsyncWrite + Unpin, from: Option<(std::net::IpAddr, Wrong)>, conn: Option<&Conn>) {
    let mut r = BufReader::new(r);
    let mut session = Session::default();
    let mut buf = Vec::new();
    loop {
        buf.clear();
        let Ok(n) = (&mut r).take(MAX_LINE as u64 + 2).read_until(b'\n', &mut buf).await else { return };
        if n == 0 { return }
        if let Some(conn) = conn {
            let open_door = app.upgrade().is_some_and(|a| a.data().settings.network.tcp_password.is_none());
            conn.heard(open_door || session.authenticated_hash.is_some());
        }
        let line = buf.strip_suffix(b"\r\n").or_else(|| buf.strip_suffix(b"\n")).unwrap_or(&buf);
        let reply = if line.len() > MAX_LINE {
            Reply { text: "ERR line too long".into(), close: true }
        } else {
            let Some(app) = app.upgrade() else { return };
            let text = String::from_utf8_lossy(line).trim().to_string();
            if !is_password(&text) {
                answer(&app, &text, &mut session)
            } else if let Some(began) = match &from { None => Some(None), Some((ip, wrong)) => wait_turn(wrong, *ip).await.map(Some) } {
                // The check is slow on purpose (thousands of hash rounds): off the async workers.
                let mut s = std::mem::take(&mut session);
                let Ok((out, s)) = tokio::task::spawn_blocking(move || { let out = answer(&app, &text, &mut s); (out, s) }).await else { return };
                session = s;
                if let (Some((ip, wrong)), Some(began)) = (&from, began) {
                    let mut wrong = wrong.lock().unwrap_or_else(|e| e.into_inner());
                    if out.text.starts_with("ERR wrong password") {
                        wrong.insert(*ip, Turn::Wrong(Instant::now()));
                    } else if wrong.get(ip) == Some(&Turn::Checking(began)) {
                        // Not wrong: this address is not held up after all.
                        wrong.remove(ip);
                    }
                }
                out
            } else {
                reply("ERR too fast: wait a second and try again")
            }
        };
        if let Some(conn) = conn && session.authenticated_hash.is_some() { conn.heard(true) }
        if reply.text.starts_with("ERR wrong password") { tokio::time::sleep(Duration::from_secs(1)).await }
        if w.write_all(format!("{}\r\n", reply.text).as_bytes()).await.is_err() || reply.close { return }
    }
}

/// One connection's state: which password it proved and how many wrong ones it sent.
#[derive(Default, Debug)]
pub struct Session { authenticated_hash: Option<String>, wrong: u32 }

#[derive(Debug, PartialEq)]
pub struct Reply { pub text: String, pub close: bool }

fn reply(text: impl Into<String>) -> Reply { Reply { text: text.into(), close: false } }

/// The answer to one line. Words are not case-sensitive; an empty line gets no command run.
pub fn answer(app: &App, line: &str, session: &mut Session) -> Reply {
    // A web browser, not gear: a page on some device on the network posting here (`POST / HTTP/1.1`). Its first
    // line ends the connection, so nothing in what it posts is read as a command.
    if line.split_whitespace().last().is_some_and(|w| w.get(..5).is_some_and(|p| p.eq_ignore_ascii_case("HTTP/"))) {
        return Reply { text: "ERR this port takes plain commands, not web pages".into(), close: true };
    }
    let mut words = line.split_whitespace();
    let verb = words.next().unwrap_or("").to_ascii_lowercase();
    let args: Vec<&str> = words.collect();
    let needed = app.data().settings.network.tcp_password.clone();
    match verb.as_str() {
        "" => return reply("ERR empty line"),
        "help" | "?" => return reply(HELP),
        "ping" => return reply("OK pong"),
        "quit" | "exit" | "bye" => return Reply { text: "OK bye".into(), close: true },
        "password" | "pass" => {
            let typed = line.split_once(char::is_whitespace).map_or("", |(_, p)| p.trim());
            return match needed {
                None => reply("OK no password needed"),
                Some(h) if password::verify(typed, &h) => {
                    session.authenticated_hash = Some(h);
                    reply("OK")
                }
                Some(_) => {
                    session.wrong += 1;
                    Reply { text: "ERR wrong password".into(), close: session.wrong >= MAX_WRONG }
                }
            };
        }
        _ => {}
    }
    if needed.is_some() && needed != session.authenticated_hash {
        return reply("ERR password needed: send password <password> first");
    }
    let cmd = match (verb.as_str(), args.first().map(|a| a.to_ascii_lowercase()).as_deref()) {
        ("next", _) => Command::Next,
        ("prev" | "previous" | "back", _) => Command::Prev,
        ("clear", None | Some("all")) => Command::ClearAll,
        ("clear", Some("slide" | "text")) => Command::ClearSlide,
        ("clear", Some("media" | "video")) => Command::ClearMedia,
        ("clear", Some("audio")) => Command::ClearAudio,
        ("clear", Some(_)) => return reply("ERR clear what? all, slide, media or audio"),
        ("logo", _) => Command::Logo,
        ("go" | "goto", _) => match go(app, &args) {
            Ok(cmd) => cmd,
            Err(e) => return reply(format!("ERR {e}")),
        },
        ("status", _) => return reply(status(app)),
        _ => return reply(format!("ERR unknown command {verb:?}; send help")),
    };
    // Gear acts on whatever is on screen now: the newest version is the base.
    let base = Some(app.live().version);
    let out = app.command(Envelope { id: format!("tcp-{}", Uuid::new_v4().simple()), base, cmd });
    if out.ok { reply("OK") } else { reply(format!("ERR {}", out.error.unwrap_or_default())) }
}

/// `go <item> [<slide>]`: the item's place in the current service and the slide in it, both from 1.
fn go(app: &App, args: &[&str]) -> Result<Command, String> {
    let num = |i: usize| args.get(i).map(|a| a.parse::<usize>().ok().filter(|n| *n >= 1).ok_or_else(|| format!("{a:?} is not a number from 1")));
    let item = num(0).ok_or("go needs an item number")??;
    let slide = num(1).transpose()?.unwrap_or(1);
    let data = app.data();
    let items = data.service().map(|s| s.items.as_slice()).unwrap_or_default();
    let it = items.get(item - 1).ok_or_else(|| format!("there is no item {item} (the service has {})", items.len()))?;
    let count = crate::slides::build_item(&data, it).2.len();
    if slide > count { return Err(format!("item {item} has {count} slides")) }
    Ok(Command::Show { item_id: it.id, slide: slide - 1 })
}

/// `OK live <item> <slide> <slides> <title>`, or `OK nothing live`.
fn status(app: &App) -> String {
    let v = app.live_view();
    let (Some(c), Some(item)) = (&v.cursor, &v.item) else { return "OK nothing live".into() };
    let data = app.data();
    let place = data.service().and_then(|s| s.items.iter().position(|i| i.id == c.item_id)).map_or(0, |p| p + 1);
    let title = item.title.replace(['\r', '\n'], " ");
    format!("OK live {place} {} {} {title}", c.slide + 1, item.count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{app::test_app, model::{ItemKind, ServiceItem}};
    use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt};

    fn with_items(app: &App) {
        let mut d = app.data();
        for (t, body) in [("Welcome", "Hello\n\nStand"), ("Notices", "Coffee")] {
            d.services[0].items.push(ServiceItem { id: Uuid::new_v4(), kind: ItemKind::Text { title: t.into(), body: body.into(), layout: Default::default() }, background: None, notes: String::new(), theme: None });
        }
    }

    #[test]
    fn lines_run_commands_and_answer_ok_or_err() {
        let app = test_app();
        with_items(&app);
        let mut s = Session::default();
        let mut say = |l: &str| answer(&app, l, &mut s).text;
        assert_eq!(say("status"), "OK nothing live");
        assert_eq!(say("NEXT"), "OK");
        assert_eq!(say("status"), "OK live 1 1 2 Welcome");
        assert_eq!(say("go 2"), "OK");
        assert_eq!(say("status"), "OK live 2 1 1 Notices");
        assert_eq!(say("go 1 2"), "OK");
        assert_eq!(say("status"), "OK live 1 2 2 Welcome");
        assert_eq!(say("prev"), "OK");
        assert_eq!(say("go 3"), "ERR there is no item 3 (the service has 2)");
        assert_eq!(say("go 1 5"), "ERR item 1 has 2 slides");
        assert_eq!(say("go x"), "ERR \"x\" is not a number from 1");
        assert_eq!(say("go"), "ERR go needs an item number");
        assert_eq!(say("clear slide"), "OK");
        assert!(app.live().frame.slide.is_none());
        assert_eq!(say("clear sideways"), "ERR clear what? all, slide, media or audio");
        assert_eq!(say("clear"), "OK");
        assert_eq!(say("dance"), "ERR unknown command \"dance\"; send help");
        assert_eq!(say("help"), HELP);
        assert_eq!(say("ping"), "OK pong");
        assert_eq!(say("password x"), "OK no password needed");
        assert_eq!(answer(&app, "quit", &mut Session::default()), Reply { text: "OK bye".into(), close: true });
    }

    #[test]
    fn a_password_must_come_first_and_three_wrong_ones_close_the_line() {
        let app = test_app();
        with_items(&app);
        app.data().settings.network.tcp_password = Some(password::hash("lights"));
        let mut s = Session::default();
        assert_eq!(answer(&app, "next", &mut s).text, "ERR password needed: send password <password> first");
        assert_eq!(answer(&app, "ping", &mut s).text, "OK pong");
        assert_eq!(answer(&app, "password nope", &mut s), Reply { text: "ERR wrong password".into(), close: false });
        assert_eq!(answer(&app, "password lights", &mut s).text, "OK");
        assert_eq!(answer(&app, "next", &mut s).text, "OK");
        app.data().settings.network.tcp_password = Some(password::hash("stage"));
        assert_eq!(answer(&app, "next", &mut s).text, "ERR password needed: send password <password> first");
        assert_eq!(answer(&app, "password stage", &mut s).text, "OK");
        assert_eq!(answer(&app, "next", &mut s).text, "OK");
        let mut s = Session::default();
        answer(&app, "password a", &mut s);
        answer(&app, "password b", &mut s);
        assert!(answer(&app, "password c", &mut s).close);
    }

    /// One connection: what it sends, and every line it gets back until the app closes it.
    async fn talk(app: &Arc<App>, from: Option<(std::net::IpAddr, Wrong)>, send: &str) -> Vec<String> {
        let (client, server) = tokio::io::duplex(MAX_LINE * 2);
        let (r, w) = tokio::io::split(server);
        let task = tokio::spawn(serve_lines(Arc::downgrade(app), r, w, from));
        let (r, mut w) = tokio::io::split(client);
        w.write_all(send.as_bytes()).await.unwrap();
        w.shutdown().await.unwrap();
        let mut lines = BufReader::new(r).lines();
        let mut got = Vec::new();
        while let Ok(Some(l)) = lines.next_line().await { got.push(l) }
        task.await.unwrap();
        got
    }

    #[tokio::test]
    async fn a_web_page_posting_here_is_turned_away_before_its_commands_are_read() {
        let app = test_app();
        with_items(&app);
        let got = talk(&app, None, "POST / HTTP/1.1\r\nHost: 192.168.1.20:4319\r\nContent-Type: text/plain\r\n\r\nnext\r\nclear\r\n").await;
        assert_eq!(got, ["ERR this port takes plain commands, not web pages"], "one answer, then closed");
        assert!(app.live().cursor.is_none(), "the posted `next` never ran");
        for first in ["GET / HTTP/1.1", "options * http/1.0", "next HTTP/1.1"] {
            assert!(answer(&app, first, &mut Session::default()).close, "{first}");
        }
        assert_eq!(answer(&app, "next", &mut Session::default()).text, "OK", "gear is served as before");
    }

    #[tokio::test]
    async fn a_wrong_password_holds_up_every_connection_from_that_address() {
        let app = test_app();
        with_items(&app);
        app.data().settings.network.tcp_password = Some(password::hash("lights"));
        let wrong = Wrong::default();
        let (guesser, desk): (std::net::IpAddr, std::net::IpAddr) = ("192.168.1.66".parse().unwrap(), "192.168.1.30".parse().unwrap());
        // The right password is never held up, however often gear connects.
        for _ in 0..3 {
            assert_eq!(talk(&app, Some((desk, wrong.clone())), "password lights\r\nnext\r\n").await, ["OK", "OK"]);
        }
        let from = || Some((guesser, wrong.clone()));
        wrong.lock().unwrap().insert(guesser, Turn::Wrong(Instant::now()));
        assert_eq!(talk(&app, from(), "password lights\r\n").await, ["ERR too fast: wait a second and try again"], "a second connection buys no extra guess");
        assert_eq!(talk(&app, Some((desk, wrong.clone())), "password lights\r\n").await, ["OK"], "another address is not held up");
        wrong.lock().unwrap().clear();
        assert_eq!(talk(&app, from(), "password nope\r\n").await, ["ERR wrong password"]);
        assert!(matches!(wrong.lock().unwrap().get(&guesser), Some(Turn::Wrong(_))), "noted for the next connection");
        assert_eq!(talk(&app, from(), "pass lights\r\nping\r\n").await, ["OK", "OK pong"], "a second later the right one works");
    }

    #[test]
    fn a_try_is_counted_as_it_starts_so_tries_at_once_get_one_turn() {
        let wrong = Wrong::default();
        let ip: std::net::IpAddr = "192.168.1.66".parse().unwrap();
        assert!(matches!(take_turn(&wrong, ip), TurnIs::Yours(_)), "the first try goes ahead");
        assert_eq!(take_turn(&wrong, ip), TurnIs::Busy, "a second one sent meanwhile, on another connection, waits");
        assert!(matches!(take_turn(&wrong, "192.168.1.30".parse().unwrap()), TurnIs::Yours(_)), "another address does not");
    }

    /// T1/B66: gear that opens two connections at once and sends the right password on both gets in on both; a try
    /// that waited behind a wrong one is still refused.
    #[tokio::test]
    async fn a_right_password_waits_for_one_being_checked_instead_of_being_refused() {
        let app = test_app();
        with_items(&app);
        app.data().settings.network.tcp_password = Some(password::hash("lights"));
        let wrong = Wrong::default();
        let desk: std::net::IpAddr = "192.168.1.30".parse().unwrap();
        // A try from the desk is being checked on its other connection.
        let TurnIs::Yours(began) = take_turn(&wrong, desk) else { panic!("the first try goes ahead") };
        let (w2, app2) = (wrong.clone(), app.clone());
        let second = tokio::spawn(async move { talk(&app2, Some((desk, w2)), "password lights\r\nnext\r\n").await });
        tokio::time::sleep(Duration::from_millis(150)).await;
        assert!(!second.is_finished(), "it waits while the first is checked");
        // The first was right: the address is free again and the second goes ahead.
        wrong.lock().unwrap().remove(&desk);
        assert_eq!(second.await.unwrap(), ["OK", "OK"]);
        // The first was wrong: the one waiting behind it gets no extra guess.
        assert!(matches!(take_turn(&wrong, desk), TurnIs::Yours(_)));
        let (w2, app2) = (wrong.clone(), app.clone());
        let second = tokio::spawn(async move { talk(&app2, Some((desk, w2)), "password lights\r\n").await });
        tokio::time::sleep(Duration::from_millis(150)).await;
        wrong.lock().unwrap().insert(desk, Turn::Wrong(Instant::now()));
        assert_eq!(second.await.unwrap(), ["ERR too fast: wait a second and try again"]);
        // A check whose connection went away mid-way does not hold the address up for good.
        wrong.lock().unwrap().insert(desk, Turn::Checking(began - CHECK_WAIT));
        assert!(matches!(take_turn(&wrong, desk), TurnIs::Yours(_)));
    }

    /// B27: eight connections that send nothing (gear that lost power or Wi-Fi, or a device holding places) do not
    /// keep the real gear out: the one quiet longest is closed for the new one.
    #[tokio::test]
    async fn a_ninth_connection_closes_the_one_quiet_longest_instead_of_being_turned_away() {
        let app = test_app();
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        { let mut d = app.data(); d.settings.network.tcp = true; d.settings.network.tcp_port = port; }
        sync(&app).unwrap();
        let mut silent = Vec::new();
        for _ in 0..MAX_CONNECTIONS {
            silent.push(tokio::net::TcpStream::connect(("127.0.0.1", port)).await.unwrap());
            tokio::time::sleep(Duration::from_millis(30)).await;
        }
        let stream = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        let (r, mut w) = stream.into_split();
        let mut lines = tokio::io::BufReader::new(r).lines();
        w.write_all(b"ping\r\n").await.unwrap();
        let got = tokio::time::timeout(Duration::from_secs(5), lines.next_line()).await.expect("answered");
        assert_eq!(got.unwrap().as_deref(), Some("OK pong"));
        // The first one, quiet longest, was closed.
        let mut b = [0u8; 1];
        let first = tokio::time::timeout(Duration::from_secs(5), silent[0].read(&mut b)).await.expect("closed");
        assert!(matches!(first, Ok(0) | Err(_)));
        app.data().settings.network.tcp = false;
        sync(&app).unwrap();
    }

    #[tokio::test]
    async fn command_length_excludes_the_line_ending() {
        let app = test_app();
        let (client, server) = tokio::io::duplex(MAX_LINE * 2);
        let (r, w) = tokio::io::split(server);
        let task = tokio::spawn(serve_lines(Arc::downgrade(&app), r, w, None));
        let (r, mut w) = tokio::io::split(client);
        let mut lines = BufReader::new(r).lines();
        w.write_all(format!("ping{}\r\n", " ".repeat(MAX_LINE - 4)).as_bytes()).await.unwrap();
        assert_eq!(lines.next_line().await.unwrap().as_deref(), Some("OK pong"));
        w.write_all(format!("ping{}\n", " ".repeat(MAX_LINE - 3)).as_bytes()).await.unwrap();
        assert_eq!(lines.next_line().await.unwrap().as_deref(), Some("ERR line too long"));
        assert_eq!(lines.next_line().await.unwrap(), None);
        task.await.unwrap();
    }

    #[tokio::test]
    async fn off_by_default_and_listens_only_when_turned_on() {
        let app = test_app();
        assert_eq!(sync(&app), Ok(()));
        assert_eq!(running_port(&app), None, "off by default");
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        { let mut d = app.data(); d.settings.network.tcp = true; d.settings.network.tcp_port = port; }
        sync(&app).unwrap();
        assert_eq!(running_port(&app), Some(port));
        let stream = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        let (r, mut w) = stream.into_split();
        let mut lines = tokio::io::BufReader::new(r).lines();
        w.write_all(b"ping\r\n").await.unwrap();
        assert_eq!(lines.next_line().await.unwrap().as_deref(), Some("OK pong"));
        w.write_all(&vec![b'a'; MAX_LINE + 10]).await.unwrap();
        assert_eq!(lines.next_line().await.unwrap().as_deref(), Some("ERR line too long"));
        assert_eq!(lines.next_line().await.unwrap(), None, "closed");
        // Turned off: the port is let go.
        app.data().settings.network.tcp = false;
        sync(&app).unwrap();
        assert_eq!(running_port(&app), None);
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        assert!(std::net::TcpListener::bind(("0.0.0.0", port)).is_ok(), "the port is free again");
    }
}
