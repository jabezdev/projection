use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use crate::capture::{Backend, Captures};

use super::*;

struct FakePage(Arc<Mutex<Vec<String>>>);

impl Page for FakePage {
    fn press(&self, key: &str) {
        self.0.lock().unwrap().push(key.to_string());
    }
    fn reload(&self) {
        self.0.lock().unwrap().push("reload".into());
    }
}

type Opened = (String, String, (u32, u32));

struct FakeHost {
    opened: Mutex<Vec<Opened>>,
    log: Arc<Mutex<Vec<String>>>,
    fail: bool,
}

impl Host for FakeHost {
    fn open(&self, title: &str, url: &str, size: (u32, u32)) -> anyhow::Result<Arc<dyn Page>> {
        anyhow::ensure!(!self.fail, "no webview");
        self.opened.lock().unwrap().push((title.into(), url.into(), size));
        Ok(Arc::new(FakePage(self.log.clone())))
    }
}

struct Screens {
    attempts: AtomicUsize,
    ready_after: usize,
}

struct Stream;
impl CaptureStream for Stream {}

impl Backend for Screens {
    fn name(&self) -> &'static str {
        "fake"
    }
    fn label(&self) -> &'static str {
        "Fake"
    }
    fn sources(&self) -> anyhow::Result<Vec<CaptureSource>> {
        Ok(vec![])
    }
    fn own_window(&self, title: &str) -> Option<CaptureSource> {
        Some(CaptureSource::new(CaptureKind::Window, format!("window:|{title}"), title))
    }
    fn start(&self, source: &CaptureSource, slot: FrameSlot) -> anyhow::Result<Box<dyn CaptureStream>> {
        anyhow::ensure!(self.attempts.fetch_add(1, Ordering::SeqCst) >= self.ready_after, "window not there yet");
        assert!(source.id.starts_with("window:|PALTO web source"));
        slot.publish(2, 2, 8, vec![9; 16]);
        Ok(Box::new(Stream))
    }
}

fn web_source(address: &str) -> CaptureSource {
    CaptureSource::new(CaptureKind::Web, address, "Page")
}

fn wait(mut done: impl FnMut() -> bool) -> bool {
    for _ in 0..100 {
        if done() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

fn captures(host: Arc<FakeHost>, ready_after: usize) -> (Captures, Arc<Web>) {
    let web = Arc::new(Web::new(host));
    let screens: Arc<dyn Backend> = Arc::new(Screens { attempts: AtomicUsize::new(0), ready_after });
    (Captures::with_backends(vec![screens], vec![web.clone()], ""), web)
}

#[test]
fn a_web_source_opens_a_hidden_window_captures_it_and_closes_it_again() {
    let host = Arc::new(FakeHost { opened: Mutex::default(), log: Arc::default(), fail: false });
    let (captures, web) = captures(host.clone(), 1);
    let mut source = web_source("https://youtu.be/dQw4w9WgXcQ?t=10");
    source.mode = Some("1920x1080".into());
    captures.set_active(std::slice::from_ref(&source));
    assert!(wait(|| captures.frame(&source.id).is_some() && web.page(&source.id).is_some()));
    let opened = host.opened.lock().unwrap().clone();
    assert_eq!(opened.len(), 1);
    assert!(opened[0].1.starts_with("https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ") && opened[0].1.ends_with("&start=10"));
    assert_eq!(opened[0].2, (1920, 1080));
    web.page(&source.id).unwrap().press("next");
    assert_eq!(host.log.lock().unwrap().as_slice(), ["next"]);
    captures.shutdown();
    assert!(wait(|| web.page(&source.id).is_none()), "the page is forgotten once the source stops");
}

#[test]
fn a_page_that_cannot_open_or_a_bad_address_shows_why() {
    let host = Arc::new(FakeHost { opened: Mutex::default(), log: Arc::default(), fail: true });
    let (captures, _) = captures(host, 0);
    let (broken, typo) = (web_source("https://example.com"), web_source("javascript:alert(1)"));
    captures.set_active(&[broken.clone(), typo.clone()]);
    assert!(wait(|| captures.status().iter().any(|s| s.id == broken.id && s.error.as_deref().is_some_and(|e| e.contains("Cannot open the page")))));
    let status = captures.status();
    assert!(status.iter().find(|s| s.id == typo.id).unwrap().error.as_deref().unwrap().contains("Only http and https"));
}

#[test]
fn leaving_and_returning_within_a_moment_keeps_the_same_page() {
    let host = Arc::new(FakeHost { opened: Mutex::default(), log: Arc::default(), fail: false });
    let (captures, _) = captures(host.clone(), 0);
    let source = web_source("https://example.com/news");
    captures.set_active(std::slice::from_ref(&source));
    assert!(wait(|| captures.frame(&source.id).is_some()));
    captures.set_active(&[]);
    captures.set_active(std::slice::from_ref(&source));
    assert!(captures.frame(&source.id).is_some());
    assert_eq!(host.opened.lock().unwrap().len(), 1, "no reload, a YouTube video keeps playing");
}

#[test]
fn the_render_size_comes_from_the_mode_with_a_safe_default() {
    assert_eq!(size_of(Some("1920x1080")), (1920, 1080));
    assert_eq!(size_of(None), (1280, 720));
    assert_eq!(size_of(Some("nonsense")), (1280, 720));
    assert_eq!(size_of(Some("100000x1")), (1280, 720));
}

#[test]
fn key_presses_become_scripts_only_for_known_keys() {
    assert!(host::press_script("next").unwrap().contains("ArrowRight"));
    assert!(host::press_script("previous").unwrap().contains("ArrowLeft"));
    assert!(host::press_script("rm -rf").is_none());
}
