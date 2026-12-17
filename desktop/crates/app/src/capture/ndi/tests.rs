use std::sync::Mutex;

use render_engine::PixelFrame;

use super::*;

struct Fake {
    connects: Mutex<Vec<String>>,
    pictures: Mutex<usize>,
}

struct FakeFeed(usize);

impl Feed for FakeFeed {
    fn next(&mut self, _wait: Duration, on_frame: &mut dyn FnMut(Frame<'_>)) -> anyhow::Result<bool> {
        if self.0 == 0 {
            std::thread::sleep(Duration::from_millis(10));
            return Ok(false);
        }
        self.0 -= 1;
        on_frame(Frame { width: 2, height: 2, stride: 8, data: &[7; 16] });
        Ok(true)
    }
}

impl Runtime for Fake {
    fn sources(&self) -> anyhow::Result<Vec<String>> {
        Ok(vec!["PC2 (Camera)".into(), "PC1 (OBS)".into(), "PC1 (OBS)".into()])
    }

    fn connect(&'static self, name: &str) -> anyhow::Result<Box<dyn Feed>> {
        anyhow::ensure!(name != "PC9 (Gone)", "The NDI source is not on the network");
        self.connects.lock().unwrap().push(name.into());
        Ok(Box::new(FakeFeed(*self.pictures.lock().unwrap())))
    }
}

fn fake() -> Result<Loaded, String> {
    Ok(Box::leak(Box::new(Fake { connects: Mutex::default(), pictures: Mutex::new(3) })))
}

fn missing() -> Result<Loaded, String> {
    Err("The NDI runtime is not installed.".into())
}

fn source(name: &str) -> CaptureSource {
    CaptureSource::new(CaptureKind::Ndi, name, name)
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

#[test]
fn sources_are_sorted_and_listed_once() {
    let input = NdiInput::with(fake);
    let names: Vec<String> = input.sources().unwrap().into_iter().map(|s| s.name).collect();
    assert_eq!(names, ["PC1 (OBS)", "PC2 (Camera)"]);
    assert!(input.problem().is_none());
}

#[test]
fn without_the_runtime_the_input_explains_what_to_install() {
    let input = NdiInput::with(missing);
    assert!(input.problem().unwrap().contains("not installed"));
    assert!(input.sources().is_err());
    assert!(input.start(&source("PC1 (OBS)"), FrameSlot::default(), &Env { screens: None }).is_err());
}

#[test]
fn frames_reach_the_slot_and_a_source_that_vanishes_is_reported() {
    let input = NdiInput::with(fake);
    let slot = FrameSlot::default();
    let stream = input.start(&source("PC1 (OBS)"), slot.clone(), &Env { screens: None }).unwrap();
    assert!(wait(|| slot.frame(Instant::now()).is_some_and(|f| f.size() == (2, 2))));
    drop(stream);
    let gone = FrameSlot::default();
    let _stream = input.start(&source("PC9 (Gone)"), gone.clone(), &Env { screens: None }).unwrap();
    assert!(wait(|| gone.lost().is_some_and(|e| e.contains("not on the network"))));
}
