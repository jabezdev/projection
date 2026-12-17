mod ffi;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use protocol::{CaptureKind, CaptureSource};

use super::{CaptureStream, Env, FrameSlot, Input};
pub use ffi::Ndi;

const WAIT: Duration = Duration::from_millis(100);
const SILENCE: Duration = Duration::from_secs(5);
const RETRY: Duration = Duration::from_secs(2);

pub struct Frame<'a> {
    pub width: u32,
    pub height: u32,
    pub stride: usize,
    pub data: &'a [u8],
}

pub trait Feed: Send {
    fn next(&mut self, wait: Duration, on_frame: &mut dyn FnMut(Frame<'_>)) -> anyhow::Result<bool>;
}

pub trait Runtime: Send + Sync + 'static {
    fn sources(&self) -> anyhow::Result<Vec<String>>;
    fn connect(&'static self, name: &str) -> anyhow::Result<Box<dyn Feed>>;
}

type Loaded = &'static dyn Runtime;

pub struct NdiInput {
    runtime: OnceLock<Result<Loaded, String>>,
    load: fn() -> Result<Loaded, String>,
}

fn load_real() -> Result<Loaded, String> {
    Ok(Box::leak(Box::new(Ndi::load()?)))
}

impl NdiInput {
    pub fn new() -> Self {
        Self { runtime: OnceLock::new(), load: load_real }
    }

    #[cfg(test)]
    fn with(load: fn() -> Result<Loaded, String>) -> Self {
        Self { runtime: OnceLock::new(), load }
    }

    fn runtime(&self) -> Result<Loaded, String> {
        self.runtime.get_or_init(self.load).clone()
    }
}

struct Running(Arc<AtomicBool>);

impl CaptureStream for Running {}

impl Drop for Running {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

fn receive(runtime: Loaded, name: &str, slot: &FrameSlot, running: &AtomicBool) {
    while running.load(Ordering::Acquire) {
        let mut feed = match runtime.connect(name) {
            Ok(feed) => feed,
            Err(e) => {
                slot.lose(format!("{e:#}"));
                pause(running, RETRY);
                continue;
            }
        };
        let mut last = Instant::now();
        while running.load(Ordering::Acquire) {
            let result = feed.next(WAIT, &mut |frame| slot.publish(frame.width, frame.height, frame.stride, frame.data.to_vec()));
            match result {
                Ok(true) => last = Instant::now(),
                Ok(false) if last.elapsed() > SILENCE => {
                    slot.lose(format!("No picture from the NDI source \"{name}\". Is it still running on its computer?"));
                    last = Instant::now();
                }
                Ok(false) => {}
                Err(e) => {
                    slot.lose(format!("{e:#}"));
                    break;
                }
            }
        }
        pause(running, RETRY);
    }
}

fn pause(running: &AtomicBool, total: Duration) {
    let started = Instant::now();
    while running.load(Ordering::Acquire) && started.elapsed() < total {
        std::thread::sleep(Duration::from_millis(100));
    }
}

impl Input for NdiInput {
    fn kind(&self) -> CaptureKind {
        CaptureKind::Ndi
    }

    fn label(&self) -> &'static str {
        "NDI sources on the network"
    }

    fn problem(&self) -> Option<String> {
        self.runtime().err()
    }

    fn sources(&self) -> anyhow::Result<Vec<CaptureSource>> {
        let runtime = self.runtime().map_err(|e| anyhow::anyhow!(e))?;
        let mut names = runtime.sources()?;
        names.sort();
        names.dedup();
        Ok(names.into_iter().map(|name| CaptureSource::new(CaptureKind::Ndi, name.clone(), name)).collect())
    }

    fn start(&self, source: &CaptureSource, slot: FrameSlot, _env: &Env) -> anyhow::Result<Box<dyn CaptureStream>> {
        let runtime = self.runtime().map_err(|e| anyhow::anyhow!(e))?;
        let name = source.id.clone();
        let running = Arc::new(AtomicBool::new(true));
        let keep = running.clone();
        std::thread::Builder::new().name("capture-ndi".into()).spawn(move || receive(runtime, &name, &slot, &keep))?;
        Ok(Box::new(Running(running)))
    }
}

#[cfg(test)]
mod tests;
