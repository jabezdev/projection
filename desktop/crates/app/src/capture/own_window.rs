use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::{CaptureStream, Env, FrameSlot};

const OPEN_TIMEOUT: Duration = Duration::from_secs(10);
pub(super) const POLL: Duration = Duration::from_millis(100);

pub(super) struct Running(pub(super) Arc<AtomicBool>);

impl CaptureStream for Running {}

impl Drop for Running {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

pub(super) fn start(env: &Env, title: &str, slot: &FrameSlot, running: &AtomicBool) -> anyhow::Result<Option<Box<dyn CaptureStream>>> {
    let backend = env.screens.clone().ok_or_else(|| anyhow::anyhow!("This needs a screen capture method, and none is available on this computer"))?;
    let Some(window) = backend.own_window(title) else {
        anyhow::bail!("The screen capture method {} cannot capture app windows; choose another in Settings, System", backend.label());
    };
    let deadline = Instant::now() + OPEN_TIMEOUT;
    loop {
        match backend.start(&window, slot.clone()) {
            Ok(stream) => return Ok(Some(stream)),
            Err(e) if Instant::now() >= deadline => return Err(e),
            Err(_) => std::thread::sleep(POLL * 2),
        }
        if !running.load(Ordering::Acquire) {
            return Ok(None);
        }
    }
}

pub(super) fn size(mode: Option<&str>) -> Option<(u32, u32)> {
    let (w, h) = mode?.split_once('x')?;
    let (w, h) = (w.parse::<u32>().ok()?, h.parse::<u32>().ok()?);
    ((320..=3840).contains(&w) && (180..=2160).contains(&h)).then_some((w, h))
}
