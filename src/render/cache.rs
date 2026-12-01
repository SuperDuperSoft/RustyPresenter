//! Renders slides on one worker thread and keeps recent results, so going back to a slide or
//! redrawing a thumbnail costs nothing and the UI thread never waits on text rendering.
use super::{Fonts, Premul, Rendered, TextSlide, render_text};
use super::design::PremulPicture;
use crate::model::{PassageSlide, Theme};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Condvar, Mutex, atomic::{AtomicU64, Ordering}};
use tokio::sync::oneshot;

/// Everything that decides how a text slide looks.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RenderKey {
    pub text: String,
    pub footer: Option<String>,
    pub reference: Option<String>,
    pub scripture: bool,
    /// Largest text size; 0 = the theme's (`TextSlide::size`).
    pub size: u32,
    /// The passage whose slides share one size (`TextSlide::passage`). Shared: the keys of all the slides of a
    /// passage can hold the one copy, instead of the whole passage once per slide.
    pub passage: Arc<[PassageSlide]>,
    /// More Bibles on the slide (`TextSlide::parallel`).
    pub parallel: Option<crate::scripture::Parallel>,
    pub theme: Theme,
    pub canvas: (u32, u32),
    /// A designed slide (N26) to draw instead of the text: then only `theme`'s font and `canvas` count.
    pub design: Option<DesignKey>,
}

/// A designed slide as the renderer draws it: the slide as JSON (so the key can be hashed) and the folder its
/// pictures are in.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DesignKey { pub json: String, pub assets: std::path::PathBuf }

impl RenderKey {
    /// A design key made without its picture folder (`design` with an empty path) gets `dir`.
    pub fn with_assets(mut self, dir: std::path::PathBuf) -> RenderKey {
        if let Some(d) = &mut self.design && d.assets.as_os_str().is_empty() { d.assets = dir }
        self
    }

    /// The key that draws `design` at `canvas`, its pictures read from `assets`.
    pub fn design(design: &crate::design::Design, theme: Theme, canvas: (u32, u32), assets: std::path::PathBuf) -> RenderKey {
        RenderKey {
            text: String::new(), footer: None, reference: None, scripture: false, size: 0, passage: Default::default(), parallel: None, theme, canvas,
            design: Some(DesignKey { json: serde_json::to_string(design).unwrap_or_default(), assets }),
        }
    }
}

/// The most decoded picture bytes kept for designed slides (`design_picture`): one 4K picture, or several smaller.
const PICTURES_KEPT: usize = 48 * 1024 * 1024;

/// A picture on a designed slide, decoded. Every slide of an item, and every click step of a slide, is drawn with
/// the same pictures, so the last few are kept by their file, size and time instead of being read from the disk
/// and decoded for each one. They are kept premultiplied and shared, so a slide that uses one copies nothing.
fn design_picture(path: &std::path::Path) -> Option<PremulPicture> {
    type Key = (std::path::PathBuf, u64, Option<std::time::SystemTime>);
    static KEPT: std::sync::Mutex<VecDeque<(Key, PremulPicture)>> = std::sync::Mutex::new(VecDeque::new());
    let meta = std::fs::metadata(path).ok()?;
    let key: Key = (path.to_path_buf(), meta.len(), meta.modified().ok());
    let hit = KEPT.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(k, _)| *k == key).map(|(_, p)| p.clone());
    if hit.is_some() { return hit }
    let decoded = PremulPicture::from_straight(image::ImageReader::open(path).ok()?.with_guessed_format().ok()?.decode().ok()?.into_rgba8());
    let size = |p: &PremulPicture| p.image().as_raw().len();
    if size(&decoded) <= PICTURES_KEPT {
        let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
        kept.retain(|(k, _)| *k != key);
        kept.push_back((key, decoded.clone()));
        while kept.iter().map(|(_, p)| size(p)).sum::<usize>() > PICTURES_KEPT { kept.pop_front(); }
    }
    Some(decoded)
}

/// Draws whatever `key` asks for.
pub fn draw_key(fonts: &mut Fonts, key: &RenderKey) -> Rendered {
    if let Some(dk) = &key.design {
        let d: crate::design::Design = serde_json::from_str(&dk.json).unwrap_or_default();
        let mut picture = |a: &str| design_picture(&dk.assets.join(a));
        return super::design::render_design_premul(fonts, &d, &key.theme.font, key.canvas, &mut picture);
    }
    let slide = TextSlide {
        text: &key.text, footer: key.footer.as_deref(), reference: key.reference.as_deref(), scripture: key.scripture,
        size: key.size, passage: &key.passage, parallel: key.parallel.as_ref(),
    };
    render_text(fonts, &slide, &key.theme, key.canvas)
}

/// Default memory cap for cached pixels: 256 MB, about 32 full-HD slides. Less on a small computer (`Renderer::new`).
const DEFAULT_CAP: usize = 256 * 1024 * 1024;

/// The newest results, up to `cap` bytes of pixels. Each entry carries the count of its last use (`uses`), so a
/// hit is one map lookup: no list of keys is searched, and no key (a slide's text, theme and passage) is compared
/// or copied to keep the order. The oldest is looked for only when something has to go.
struct Lru { map: HashMap<RenderKey, (Arc<Rendered>, u64)>, uses: u64, bytes: usize, cap: usize }

impl Lru {
    fn new(cap: usize) -> Self { Self { map: HashMap::new(), uses: 0, bytes: 0, cap } }

    fn get(&mut self, k: &RenderKey) -> Option<Arc<Rendered>> {
        self.uses += 1;
        let (r, used) = self.map.get_mut(k)?;
        *used = self.uses;
        Some(r.clone())
    }

    fn put(&mut self, k: RenderKey, r: Arc<Rendered>) {
        if self.map.contains_key(&k) { return; }
        self.uses += 1;
        self.bytes += r.rgba_premul.len();
        self.map.insert(k, (r, self.uses));
        while self.bytes > self.cap && self.map.len() > 1 {
            // The least recently used; the newest (this one) is never it.
            let Some(old) = self.map.iter().min_by_key(|(_, (_, used))| *used).map(|(k, _)| k.clone()) else { break };
            if let Some((r, _)) = self.map.remove(&old) { self.bytes -= r.rgba_premul.len(); }
        }
    }
}

/// A counter of what is wanted: each `next` makes every earlier `Wanted` stale. The room bumps it for each new
/// live view, so a slide that is no longer wanted is dropped before it is drawn (rapid Next presses).
#[derive(Clone, Default)]
pub struct Generation(Arc<AtomicU64>);

impl Generation {
    /// A new generation; earlier ones are stale from now on.
    pub fn next(&self) -> Wanted { Wanted { current: self.0.clone(), mine: self.0.fetch_add(1, Ordering::AcqRel) + 1 } }
}

/// Whether the work of one generation is still wanted.
#[derive(Clone)]
pub struct Wanted { current: Arc<AtomicU64>, mine: u64 }

impl Wanted {
    pub fn still(&self) -> bool { self.current.load(Ordering::Acquire) == self.mine }
}

/// Most slides the idle queue holds; older ones are dropped first.
const IDLE_CAP: usize = 4;

struct Job { key: RenderKey, reply: oneshot::Sender<Arc<Rendered>>, wanted: Option<Wanted> }

/// Slides to draw: `urgent` ones someone waits for, in order; `idle` ones only fill the cache (prefetch) when
/// nothing else waits.
#[derive(Default)]
struct Queue { urgent: VecDeque<Job>, idle: VecDeque<RenderKey>, closed: bool }

type Shared = Arc<(Mutex<Queue>, Condvar)>;

fn blank(canvas: (u32, u32)) -> Rendered {
    let (w, h) = crate::render::layout::clamp_canvas(canvas);
    Rendered { width: w, height: h, rgba_premul: Premul::zeroed(w, h), font_px: 0.0, font_fallback: false }
}

pub struct Renderer { cache: Arc<Mutex<Lru>>, queue: Shared }

impl Renderer {
    /// A renderer with the usual cache, smaller on a computer with little memory (`platform::memory`).
    pub fn new() -> Arc<Self> { Self::with_cap(crate::platform::memory::share(DEFAULT_CAP)) }

    /// A renderer whose cache holds at most `bytes` of pixels (the newest result is always kept).
    pub fn with_cap(bytes: usize) -> Arc<Self> {
        let cache = Arc::new(Mutex::new(Lru::new(bytes)));
        let queue: Shared = Arc::default();
        let (worker_cache, worker_queue) = (cache.clone(), queue.clone());
        std::thread::Builder::new().name("slide-renderer".into()).spawn(move || {
            let mut fonts = Fonts::new();
            while let Some((key, reply)) = next_job(&worker_queue) {
                // Another request may have rendered this key while the job waited in line.
                let hit = worker_cache.lock().unwrap().get(&key);
                let r = hit.unwrap_or_else(|| {
                    // A panic while drawing one slide must not stop the renderer for every screen: show it blank.
                    let drawn = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| draw_key(&mut fonts, &key)));
                    let r = Arc::new(drawn.unwrap_or_else(|_| {
                        eprintln!("Could not draw a slide ({:?}); showing it blank", key.text.chars().take(40).collect::<String>());
                        fonts = Fonts::new();
                        blank(key.canvas)
                    }));
                    worker_cache.lock().unwrap().put(key, r.clone());
                    r
                });
                if let Some(reply) = reply { let _ = reply.send(r); }
            }
        }).expect("start the slide renderer thread");
        Arc::new(Self { cache, queue })
    }

    /// The rendered slide, from the cache or freshly drawn on the worker thread.
    pub async fn render(&self, key: RenderKey) -> Arc<Rendered> {
        self.ask(key, None).await.expect("slide renderer thread stopped")
    }

    /// As `render`, unless `wanted` goes stale before the slide is drawn: then `None`, and the work is skipped.
    pub async fn render_if(&self, key: RenderKey, wanted: Wanted) -> Option<Arc<Rendered>> {
        if !wanted.still() { return None }
        self.ask(key, Some(wanted)).await
    }

    async fn ask(&self, key: RenderKey, wanted: Option<Wanted>) -> Option<Arc<Rendered>> {
        if let Some(r) = self.cached(&key) { return Some(r); }
        let (tx, rx) = oneshot::channel();
        {
            let (q, cv) = &*self.queue;
            q.lock().unwrap().urgent.push_back(Job { key, reply: tx, wanted });
            cv.notify_one();
        }
        rx.await.ok()
    }

    /// Draws `key` into the cache when nothing else is waiting (the slides either side of the live one), so the
    /// next Next finds it ready. Already cached or queued: nothing happens.
    pub fn prefetch(&self, key: RenderKey) {
        if self.cache.lock().unwrap().map.contains_key(&key) { return }
        let (q, cv) = &*self.queue;
        let mut q = q.lock().unwrap();
        if q.idle.contains(&key) { return }
        q.idle.push_back(key);
        while q.idle.len() > IDLE_CAP { q.idle.pop_front(); }
        cv.notify_one();
    }

    pub fn cached(&self, key: &RenderKey) -> Option<Arc<Rendered>> { self.cache.lock().unwrap().get(key) }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        let (q, cv) = &*self.queue;
        q.lock().unwrap().closed = true;
        cv.notify_all();
    }
}

/// The worker's next slide: the oldest urgent one still wanted, else an idle one; `None` once the renderer is
/// gone. A stale job is dropped here, which tells its waiter (`render_if` gives `None`).
fn next_job(queue: &Shared) -> Option<(RenderKey, Option<oneshot::Sender<Arc<Rendered>>>)> {
    let (q, cv) = &**queue;
    let mut q = q.lock().unwrap();
    loop {
        if q.closed { return None }
        while let Some(job) = q.urgent.pop_front() {
            if job.wanted.as_ref().is_none_or(Wanted::still) { return Some((job.key, Some(job.reply))) }
        }
        if let Some(key) = q.idle.pop_front() { return Some((key, None)) }
        q = cv.wait(q).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(text: &str, canvas: (u32, u32)) -> RenderKey {
        RenderKey { text: text.into(), footer: None, reference: None, scripture: false, size: 0, passage: Default::default(), parallel: None, theme: Theme { font: "Noto Sans".into(), ..Theme::default() }, canvas, design: None }
    }

    #[tokio::test]
    async fn second_request_is_served_from_cache() {
        let r = Renderer::new();
        let k = key("Amazing grace", (1920, 1080));
        let a = r.render(k.clone()).await;
        let b = r.render(k).await;
        assert!(Arc::ptr_eq(&a, &b));
    }

    /// A kept picture is handed out shared (no copy per slide) and premultiplied once, on the first read and after.
    #[test]
    fn a_kept_picture_is_shared_and_premultiplied_once() {
        let path = std::env::temp_dir().join(format!("rp-design-picture-{}.png", std::process::id()));
        image::RgbaImage::from_pixel(4, 4, image::Rgba([255, 0, 0, 128])).save(&path).unwrap();
        let first = design_picture(&path).unwrap();
        let again = design_picture(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(PremulPicture::same(&first, &again), "the second read is the kept picture, not a copy");
        for p in [&first, &again] { assert_eq!(p.image().get_pixel(1, 1).0, [128, 0, 0, 128]) }
    }

    #[tokio::test]
    async fn cache_evicts_oldest_past_the_cap() {
        let r = Renderer::with_cap(2 * 1920 * 1080 * 4);
        for t in ["a", "b", "c"] { r.render(key(t, (1920, 1080))).await; }
        assert!(r.cached(&key("a", (1920, 1080))).is_none());
        assert!(r.cached(&key("c", (1920, 1080))).is_some());
    }

    #[tokio::test]
    async fn renderer_keeps_working_after_a_degenerate_canvas() {
        let r = Renderer::new();
        r.render(key("zero", (0, 0))).await;
        let ok = r.render(key("Amazing grace", (480, 270))).await;
        assert!(ok.rgba_premul.chunks(4).any(|p| p[3] > 0));
    }

    #[tokio::test]
    async fn many_concurrent_requests_all_complete() {
        let r = Renderer::new();
        let all = futures_util::future::join_all((0..64).map(|i| r.render(key(&format!("line {i}"), (480, 270))))).await;
        assert_eq!(all.len(), 64);
    }

    #[tokio::test]
    async fn a_stale_render_is_skipped_and_a_wanted_one_is_drawn() {
        let r = Renderer::new();
        let generation = Generation::default();
        let old = generation.next();
        let new = generation.next();
        assert!(!old.still() && new.still());
        assert!(r.render_if(key("old", (480, 270)), old).await.is_none(), "stale before it starts: not drawn");
        assert!(r.cached(&key("old", (480, 270))).is_none());
        assert!(r.render_if(key("new", (480, 270)), new).await.is_some());
    }

    #[test]
    fn rapid_requests_draw_only_the_newest() {
        // Ten Next presses while the renderer is busy: those that went stale in the queue are never drawn.
        let r = Renderer::new();
        let generation = Generation::default();
        let first = generation.next();
        // Holds the worker while the presses queue up behind it (a fresh renderer loads its fonts first).
        let busy = { let (r, k) = (r.clone(), key("busy", (1920, 1080))); std::thread::spawn(move || crate::ui::block_on(r.render_if(k, first))) };
        std::thread::sleep(std::time::Duration::from_millis(20));
        let waits: Vec<_> = (0..10).map(|i| {
            let (r, w) = (r.clone(), generation.next());
            std::thread::spawn(move || crate::ui::block_on(r.render_if(key(&format!("slide {i}"), (1920, 1080)), w)).is_some())
        }).collect();
        let _ = busy.join().unwrap();
        let drawn: Vec<bool> = waits.into_iter().map(|t| t.join().unwrap()).collect();
        assert!(drawn[9], "the newest is drawn");
        let skipped = drawn.iter().filter(|d| !**d).count();
        assert!(skipped >= 5, "most stale ones skipped: {drawn:?}");
        let cached = (0..9).filter(|i| r.cached(&key(&format!("slide {i}"), (1920, 1080))).is_some()).count();
        assert_eq!(cached + skipped, 9, "a skipped slide was never drawn");
    }

    #[test]
    fn prefetch_fills_the_cache_when_idle() {
        let r = Renderer::new();
        let k = key("next slide", (480, 270));
        r.prefetch(k.clone());
        let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while r.cached(&k).is_none() && std::time::Instant::now() < end { std::thread::sleep(std::time::Duration::from_millis(10)) }
        assert!(r.cached(&k).is_some());
    }

    #[test]
    fn the_worker_stops_with_the_renderer() {
        let r = Renderer::new();
        let queue = r.queue.clone();
        drop(r);
        assert!(next_job(&queue).is_none());
    }
}
