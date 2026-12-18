mod api;

use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use crossbeam::channel::{bounded, Receiver, RecvTimeoutError, Sender, TrySendError};
use render_engine::{key_matte, FeedFrame};

use crate::status::NdiStatus;

pub use api::{NdiApi, MISSING_RUNTIME};

const POLL: Duration = Duration::from_millis(500);

#[derive(Default)]
struct Shared {
    receivers: AtomicI32,
    error: Mutex<Option<String>>,
}

pub struct NdiOutput {
    frames: Sender<FeedFrame>,
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl NdiOutput {
    pub fn start(api: &Arc<NdiApi>, name: &str, key_source: bool, fps: u32) -> Result<Self, String> {
        let fill = api.sender(name)?;
        let key = if key_source { Some(api.sender(&format!("{name} Key"))?) } else { None };
        let (frames, incoming) = bounded(2);
        let shared = Arc::new(Shared::default());
        let thread = {
            let shared = shared.clone();
            std::thread::Builder::new()
                .name(format!("ndi-{name}"))
                .spawn(move || run(&fill, key.as_ref(), fps, &incoming, &shared))
                .map_err(|e| e.to_string())?
        };
        Ok(Self { frames, shared, thread: Some(thread) })
    }

    pub fn push(&self, frame: &FeedFrame) {
        if let Err(TrySendError::Full(_)) = self.frames.try_send(frame.clone()) {
            log::debug!("NDI is behind; dropping a picture");
        }
    }

    pub fn status(&self) -> NdiStatus {
        NdiStatus { receivers: self.shared.receivers.load(Ordering::Acquire), error: self.shared.error.lock().ok().and_then(|e| e.clone()) }
    }

    pub fn stop(mut self) {
        let (closed, _) = bounded(1);
        self.frames = closed;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn run(fill: &api::Sender, key: Option<&api::Sender>, fps: u32, incoming: &Receiver<FeedFrame>, shared: &Shared) {
    loop {
        let frame = match incoming.recv_timeout(POLL) {
            Ok(frame) => Some(frame),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let receivers = fill.receivers();
        shared.receivers.store(receivers, Ordering::Release);
        let Some(frame) = frame else { continue };
        if receivers <= 0 {
            continue;
        }
        fill.send(frame.width, frame.height, fps, !frame.transparent, &frame.pixels);
        if let Some(key) = key {
            key.send(frame.width, frame.height, fps, true, &key_matte(&frame.pixels));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::Ordering;

    use super::api::fake;
    use super::*;
    use crate::store::test_frame;

    fn wait_for_sent(count: usize) -> Vec<(u32, i32, i32, i32)> {
        let started = std::time::Instant::now();
        while started.elapsed() < Duration::from_secs(5) {
            let sent = fake::SENT.lock().unwrap().clone();
            if sent.len() >= count {
                return sent;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("NDI never received {count} frames");
    }

    #[test]
    fn pictures_go_out_as_rgba_with_a_key_source_beside_the_fill() {
        let _guard = fake::LOCK.lock().unwrap();
        fake::reset();
        let api = fake::api();
        let output = NdiOutput::start(&api, "PALTO Lower third", true, 30).unwrap();
        assert_eq!(fake::CREATED.load(Ordering::SeqCst), 2);
        output.push(&test_frame("a", 1, false));
        let sent = wait_for_sent(2);
        assert_eq!(sent[0], (u32::from_le_bytes(*b"RGBA"), 16, 8, 64));
        assert_eq!(sent[1].0, u32::from_le_bytes(*b"RGBX"));
        assert_eq!(output.status().receivers, 1);
        output.stop();
        assert_eq!(fake::DESTROYED.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn nothing_is_sent_while_nobody_is_watching() {
        let _guard = fake::LOCK.lock().unwrap();
        fake::reset();
        fake::RECEIVERS.store(0, Ordering::SeqCst);
        let api = fake::api();
        let output = NdiOutput::start(&api, "Quiet", false, 30).unwrap();
        output.push(&test_frame("a", 1, false));
        std::thread::sleep(Duration::from_millis(300));
        assert!(fake::SENT.lock().unwrap().is_empty());
        assert_eq!(output.status().receivers, 0);
        output.stop();
    }
}
