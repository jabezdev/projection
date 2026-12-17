use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use media_engine::camera;
use protocol::{CaptureKind, CaptureSource};

use super::{CaptureStream, Env, FrameSlot, Input};

const RETRY: Duration = Duration::from_secs(2);

pub struct Cameras;

struct Running(Arc<AtomicBool>);

impl CaptureStream for Running {}

impl Drop for Running {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl Input for Cameras {
    fn kind(&self) -> CaptureKind {
        CaptureKind::Camera
    }

    fn label(&self) -> &'static str {
        "Cameras and capture cards"
    }

    fn sources(&self) -> anyhow::Result<Vec<CaptureSource>> {
        Ok(camera::list()?.into_iter().map(|device| CaptureSource::new(CaptureKind::Camera, device.id, device.name)).collect())
    }

    fn start(&self, source: &CaptureSource, slot: FrameSlot, _env: &Env) -> anyhow::Result<Box<dyn CaptureStream>> {
        let mode = source.mode.as_deref().and_then(camera::Mode::parse).unwrap_or(camera::DEFAULT);
        let (id, name) = (source.id.clone(), source.name.clone());
        let running = Arc::new(AtomicBool::new(true));
        let keep = running.clone();
        std::thread::Builder::new().name("capture-camera".into()).spawn(move || {
            while keep.load(Ordering::Acquire) {
                let result = camera::run(&id, Some(mode), &keep, |frame| slot.publish(frame.width, frame.height, frame.stride, frame.data.to_vec()));
                match result {
                    Ok(()) => return,
                    Err(e) => {
                        log::warn!("Camera {name}: {e:#}");
                        slot.lose(format!("{e:#}"));
                    }
                }
                let mut waited = Duration::ZERO;
                while waited < RETRY && keep.load(Ordering::Acquire) {
                    std::thread::sleep(Duration::from_millis(100));
                    waited += Duration::from_millis(100);
                }
            }
        })?;
        Ok(Box::new(Running(running)))
    }
}
