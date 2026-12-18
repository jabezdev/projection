mod naming;
mod session;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crossbeam::channel::bounded;
use render_engine::FeedFrame;

use crate::encode::flatten_over_black;
use crate::status::RecordStatus;

pub use naming::{file_path, safe_name};

#[derive(Debug, Clone)]
pub struct Request {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub alpha: bool,
}

#[derive(Default)]
struct Shared {
    latest: Mutex<Option<FeedFrame>>,
    frames: AtomicU64,
    error: Mutex<Option<String>>,
    running: AtomicBool,
}

pub struct Recorder {
    shared: Arc<Shared>,
    path: PathBuf,
    started: Instant,
    thread: Option<JoinHandle<()>>,
}

impl Recorder {
    pub fn start(request: Request, path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("Cannot create the folder {}: {e}", parent.display()))?;
        }
        let shared = Arc::new(Shared { running: AtomicBool::new(true), ..Shared::default() });
        let (ready, opened) = bounded(1);
        let thread = {
            let (shared, path) = (shared.clone(), path.to_path_buf());
            std::thread::Builder::new().name("recorder".into()).spawn(move || run(&request, &path, &shared, &ready)).map_err(|e| e.to_string())?
        };
        match opened.recv_timeout(Duration::from_secs(15)) {
            Ok(Ok(())) => Ok(Self { shared, path: path.to_path_buf(), started: Instant::now(), thread: Some(thread) }),
            Ok(Err(e)) => {
                let _ = thread.join();
                Err(e)
            }
            Err(_) => {
                shared.running.store(false, Ordering::Release);
                Err("Recording took too long to start. Try again.".into())
            }
        }
    }

    pub fn push(&self, frame: &FeedFrame) {
        *self.shared.latest.lock().expect("recorder frame poisoned") = Some(frame.clone());
    }

    pub fn status(&self) -> RecordStatus {
        RecordStatus {
            path: self.path.display().to_string(),
            seconds: self.started.elapsed().as_secs(),
            frames: self.shared.frames.load(Ordering::Acquire),
            error: self.shared.error.lock().ok().and_then(|e| e.clone()),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn stop(mut self) -> Result<PathBuf, String> {
        self.shared.running.store(false, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        match self.shared.error.lock().ok().and_then(|e| e.clone()) {
            Some(e) => Err(e),
            None => Ok(self.path.clone()),
        }
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.shared.running.store(false, Ordering::Release);
    }
}

fn run(request: &Request, path: &Path, shared: &Shared, ready: &crossbeam::channel::Sender<Result<(), String>>) {
    let mut session = match session::Session::open(request, path) {
        Ok(session) => {
            let _ = ready.send(Ok(()));
            session
        }
        Err(e) => {
            let _ = ready.send(Err(e));
            return;
        }
    };
    log::info!("Recording {} with {}", path.display(), session.codec_name);
    let gap = Duration::from_micros(1_000_000 / u64::from(request.fps.max(1)));
    let started = Instant::now();
    let mut last_index = -1i64;
    while shared.running.load(Ordering::Acquire) {
        let index = (started.elapsed().as_micros() / gap.as_micros().max(1)) as i64;
        if index > last_index {
            let frame = shared.latest.lock().expect("recorder frame poisoned").clone();
            if let Some(frame) = frame.filter(|f| f.width == request.width && f.height == request.height) {
                let flat;
                let pixels: &[u8] = if request.alpha || !frame.transparent {
                    &frame.pixels
                } else {
                    flat = with_alpha(&flatten_over_black(&frame.pixels, frame.straight));
                    &flat
                };
                if let Err(e) = session.encode(pixels, request.width, index) {
                    *shared.error.lock().expect("recorder error poisoned") = Some(e);
                    break;
                }
                shared.frames.fetch_add(1, Ordering::AcqRel);
                last_index = index;
            }
        }
        let next = gap * (last_index.max(0) as u32 + 1);
        std::thread::sleep(next.saturating_sub(started.elapsed()).min(gap).max(Duration::from_millis(1)));
    }
    if let Err(e) = session.finish() {
        shared.error.lock().expect("recorder error poisoned").get_or_insert(e);
    }
}

fn with_alpha(rgb: &[u8]) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(rgb.len() / 3 * 4);
    for pixel in rgb.as_chunks::<3>().0 {
        rgba.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
    }
    rgba
}

#[cfg(test)]
mod tests {
    extern crate ffmpeg_next as ffmpeg;

    use std::sync::Arc;

    use super::*;

    fn picture(width: u32, height: u32, seq: u64, shade: u8) -> FeedFrame {
        let pixels = (0..width * height).flat_map(|_| [shade, 90, 160, 255]).collect();
        FeedFrame { id: Arc::from("a"), width, height, pixels: Arc::new(pixels), transparent: false, straight: false, repeat: false, seq }
    }

    #[test]
    fn a_recording_is_a_playable_video_of_the_right_size_and_length() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("out/test.mp4");
        let recorder = Recorder::start(Request { width: 320, height: 180, fps: 10, alpha: false }, &path).expect("recording starts");
        for step in 0..12u8 {
            recorder.push(&picture(320, 180, u64::from(step), step * 10));
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(recorder.status().frames >= 6, "pictures are being encoded");
        let saved = recorder.stop().expect("recording stops cleanly");
        assert_eq!(saved, path);
        ffmpeg::init().unwrap();
        let input = ffmpeg::format::input(&path).expect("the file opens");
        let video = input.streams().best(ffmpeg::media::Type::Video).expect("a video stream");
        let decoder = ffmpeg::codec::context::Context::from_parameters(video.parameters()).unwrap().decoder().video().unwrap();
        assert_eq!((decoder.width(), decoder.height()), (320, 180));
        let seconds = input.duration() as f64 / f64::from(ffmpeg::ffi::AV_TIME_BASE);
        assert!((0.8..2.5).contains(&seconds), "about a second long, not {seconds}");
    }

    #[test]
    fn nothing_is_recorded_into_a_folder_that_cannot_exist() {
        let dir = tempfile::tempdir().unwrap();
        let blocked = dir.path().join("file");
        std::fs::write(&blocked, "x").unwrap();
        let result = Recorder::start(Request { width: 64, height: 64, fps: 10, alpha: false }, &blocked.join("a/b.mp4"));
        assert!(result.is_err());
    }
}
