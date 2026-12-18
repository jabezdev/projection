use std::sync::atomic::AtomicUsize;

use office::State;

use crate::capture::{Backend, Captures};

use super::*;

struct FakeDeck {
    sent: Mutex<Vec<Step>>,
    ended: AtomicBool,
}

impl Deck for FakeDeck {
    fn title(&self) -> String {
        "PowerPoint Slide Show - Sermon.pptx".into()
    }

    fn state(&self) -> State {
        State { slide: 1, count: 4, ended: self.ended.load(Ordering::SeqCst) }
    }

    fn send(&self, step: Step) {
        self.sent.lock().unwrap().push(step);
    }
}

struct FakeHost {
    deck: Arc<FakeDeck>,
    opened: Mutex<Vec<((u32, u32), String)>>,
    fail: bool,
}

impl Host for FakeHost {
    fn problem(&self) -> Option<String> {
        None
    }

    fn open(&self, path: &Path, size: (u32, u32)) -> Result<Arc<dyn Deck>, String> {
        if self.fail {
            return Err("PowerPoint is busy".into());
        }
        self.opened.lock().unwrap().push((size, path.to_string_lossy().into_owned()));
        Ok(self.deck.clone())
    }
}

struct Screens {
    attempts: AtomicUsize,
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
        anyhow::ensure!(self.attempts.fetch_add(1, Ordering::SeqCst) >= 1, "window not there yet");
        assert_eq!(source.id, "window:|PowerPoint Slide Show - Sermon.pptx");
        slot.publish(2, 2, 8, vec![9; 16]);
        Ok(Box::new(Stream))
    }
}

fn wait(mut done: impl FnMut() -> bool) -> bool {
    for _ in 0..150 {
        if done() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

fn setup(fail: bool) -> (Captures, Arc<Slideshow>, Arc<FakeHost>, CaptureSource) {
    let file = std::env::temp_dir().join(format!("palto-slideshow-{}.pptx", std::process::id()));
    std::fs::write(&file, b"deck").unwrap();
    let host = Arc::new(FakeHost { deck: Arc::new(FakeDeck { sent: Mutex::default(), ended: AtomicBool::new(false) }), opened: Mutex::default(), fail });
    let show = Arc::new(Slideshow::new(host.clone()));
    let screens: Arc<dyn Backend> = Arc::new(Screens { attempts: AtomicUsize::new(0) });
    let captures = Captures::with_backends(vec![screens], vec![show.clone()], "");
    let source = CaptureSource::new(CaptureKind::Slideshow, file.to_string_lossy(), "Sermon");
    (captures, show, host, source)
}

#[test]
fn a_cued_slide_show_opens_the_deck_captures_its_window_and_takes_steps() {
    let (captures, show, host, mut source) = setup(false);
    source.mode = Some("1280x720".into());
    captures.set_active(std::slice::from_ref(&source));
    assert!(wait(|| captures.frame(&source.id).is_some() && show.deck(&source.id).is_some()));
    assert_eq!(host.opened.lock().unwrap()[0].0, (1280, 720));
    show.deck(&source.id).unwrap().send(Step::Next);
    assert!(host.deck.sent.lock().unwrap().contains(&Step::Next));
    captures.shutdown();
    assert!(wait(|| show.deck(&source.id).is_none()), "the deck is forgotten once the source stops");
}

#[test]
fn closing_the_show_in_powerpoint_turns_the_screens_black_with_a_reason() {
    let (captures, _, host, source) = setup(false);
    captures.set_active(std::slice::from_ref(&source));
    assert!(wait(|| captures.frame(&source.id).is_some()));
    host.deck.ended.store(true, Ordering::SeqCst);
    assert!(wait(|| captures.status().iter().any(|s| s.error.as_deref().is_some_and(|e| e.contains("closed in PowerPoint")))));
}

#[test]
fn a_show_that_cannot_start_or_a_deleted_file_says_why() {
    let (captures, _, _, source) = setup(true);
    captures.set_active(std::slice::from_ref(&source));
    assert!(wait(|| captures.status().iter().any(|s| s.error.as_deref().is_some_and(|e| e.contains("PowerPoint is busy")))));
    let gone = CaptureSource::new(CaptureKind::Slideshow, "/no/such/deck.pptx", "Gone");
    captures.set_active(std::slice::from_ref(&gone));
    assert!(captures.status().iter().any(|s| s.id == gone.id && s.error.as_deref().is_some_and(|e| e.contains("not on this computer"))));
}

#[test]
fn steps_come_from_words_or_a_slide_number() {
    assert_eq!(parse_step("next"), Some(Step::Next));
    assert_eq!(parse_step("last"), Some(Step::Last));
    assert_eq!(parse_step("7"), Some(Step::Goto(7)));
    assert_eq!(parse_step("0"), None);
    assert_eq!(parse_step("rm"), None);
}
