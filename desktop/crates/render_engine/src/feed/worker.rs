use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crossbeam::channel::{bounded, Receiver, RecvTimeoutError};

use crate::capture::paint_to_rgba;
use crate::output::{Renderer, Resources};
use crate::paint::Painter;
use crate::scene::Scene;

use super::*;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const KEEP_ALIVE: Duration = Duration::from_secs(1);
const IDLE_POLL: Duration = Duration::from_millis(100);

impl FeedWorker {
    pub fn spawn(resources: Resources, spec: FeedSpec) -> anyhow::Result<Self> {
        let (events, woken) = bounded(1);
        let pending = Arc::new(Pending::default());
        let running = Arc::new(AtomicBool::new(true));
        let thread = {
            let (pending, running) = (pending.clone(), running.clone());
            std::thread::Builder::new().name(format!("feed-{}", spec.id)).spawn(move || run(&resources, &spec, &pending, &woken, &running))?
        };
        Ok(Self { events, pending, running, thread: Some(thread) })
    }

    pub fn set_scene(&self, scene: Scene) {
        *self.pending.scene.lock().expect("feed scene poisoned") = Some(scene);
        let _ = self.events.try_send(());
    }

    pub fn redraw(&self) {
        self.pending.redraw.store(true, Ordering::Release);
        let _ = self.events.try_send(());
    }

    pub fn signal_stop(&self) {
        self.running.store(false, Ordering::Release);
        let _ = self.events.try_send(());
    }

    pub fn join(mut self) {
        if let Some(thread) = self.thread.take() {
            if thread.join().is_err() {
                log::error!("A feed thread panicked");
            }
        }
    }
}

fn clear_color(backdrop: [u8; 4]) -> wgpu::Color {
    let channel = |value: u8| f64::from(value) / 255.0;
    wgpu::Color { r: channel(backdrop[0]), g: channel(backdrop[1]), b: channel(backdrop[2]), a: channel(backdrop[3]) }
}

fn run(resources: &Resources, spec: &FeedSpec, pending: &Pending, woken: &Receiver<()>, running: &AtomicBool) {
    let gpu = &resources.gpu;
    let size = (spec.width, spec.height);
    let frame_gap = Duration::from_micros(1_000_000 / u64::from(spec.fps.clamp(1, 120)));
    let id: Arc<str> = Arc::from(spec.id.as_str());
    let transparent = spec.backdrop[3] < 255;
    let straight = transparent && spec.straight_alpha;
    let mut renderer = Renderer::for_role(spec.role);
    let mut painter = Painter::new(&gpu.device, FORMAT);
    painter.clear = Some(clear_color(spec.backdrop));
    let mut dirty = true;
    let mut shown_generation = u64::MAX;
    let mut last: Option<Arc<Vec<u8>>> = None;
    let mut last_sent = Instant::now();
    let mut next_frame = Instant::now();
    let mut seq = 0u64;
    let mut has_scene = false;

    while running.load(Ordering::Acquire) {
        let now = Instant::now();
        let activity = renderer.activity(now);
        let busy = has_scene && (dirty || activity.redraw || activity.generation != shown_generation);
        let wait = if busy { next_frame.saturating_duration_since(now) } else { IDLE_POLL.min(KEEP_ALIVE.saturating_sub(last_sent.elapsed())) };
        match woken.recv_timeout(wait) {
            Ok(()) | Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if !running.load(Ordering::Acquire) {
            return;
        }
        if let Some(scene) = pending.scene.lock().expect("feed scene poisoned").take() {
            renderer.set_scene(scene, &resources.media, Instant::now());
            has_scene = true;
            dirty = true;
        }
        if pending.redraw.swap(false, Ordering::AcqRel) {
            dirty = true;
        }
        let now = Instant::now();
        let activity = renderer.activity(now);
        let due = dirty || activity.redraw || activity.generation != shown_generation;
        if has_scene && due && now >= next_frame {
            let list = renderer.frame(&resources.fonts, size, now);
            let activity = renderer.activity(now);
            shown_generation = activity.generation;
            dirty = false;
            next_frame = now + frame_gap;
            let renderer = &mut renderer;
            let mut pixels = paint_to_rgba(gpu, &mut painter, &resources.fonts, &list, size, FORMAT, &mut |painter, encoder, view| {
                renderer.paint_motion(gpu, painter, &resources.fonts, encoder, view, FORMAT, [0, 0, size.0, size.1]);
            });
            if straight {
                to_straight(&mut pixels);
            }
            let pixels = Arc::new(pixels);
            last = Some(pixels.clone());
            last_sent = Instant::now();
            seq += 1;
            (spec.sink)(FeedFrame { id: id.clone(), width: size.0, height: size.1, pixels, transparent, straight, repeat: false, seq });
        } else if let Some(pixels) = &last {
            if last_sent.elapsed() >= KEEP_ALIVE && !due {
                last_sent = Instant::now();
                seq += 1;
                (spec.sink)(FeedFrame { id: id.clone(), width: size.0, height: size.1, pixels: pixels.clone(), transparent, straight, repeat: true, seq });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::media::MediaTextures;
    use crate::scene::{LyricStyle, MainScene};
    use crate::text::Fonts;
    use crate::{Gpu, OutputRole};

    fn resources() -> Resources {
        let gpu = Arc::new(Gpu::headless().expect("headless GPU"));
        Resources { gpu: gpu.clone(), fonts: Fonts::load(), media: MediaTextures::new(gpu), status: Arc::default() }
    }

    fn collect(spec_backdrop: [u8; 4], straight: bool) -> (FeedWorker, Arc<Mutex<Vec<FeedFrame>>>) {
        let frames: Arc<Mutex<Vec<FeedFrame>>> = Arc::default();
        let sink_frames = frames.clone();
        let spec = FeedSpec {
            id: "feed".into(),
            role: OutputRole::Projection,
            width: 640,
            height: 360,
            fps: 30,
            backdrop: spec_backdrop,
            straight_alpha: straight,
            sink: Arc::new(move |frame| sink_frames.lock().expect("frames").push(frame)),
        };
        (FeedWorker::spawn(resources(), spec).expect("feed worker"), frames)
    }

    fn words(text: &str) -> Scene {
        Scene::Main(MainScene { text: text.into(), transition_ms: 0.0, style: LyricStyle::default(), ..Default::default() })
    }

    fn wait_for(frames: &Mutex<Vec<FeedFrame>>, count: usize) -> Vec<FeedFrame> {
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(10) {
            let seen = frames.lock().expect("frames").clone();
            if seen.len() >= count {
                return seen;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        panic!("only {} frames arrived", frames.lock().expect("frames").len());
    }

    #[test]
    fn a_transparent_feed_keeps_the_space_around_the_words_clear() {
        let (worker, frames) = collect([0, 0, 0, 0], true);
        worker.set_scene(words("Amazing grace"));
        let frame = wait_for(&frames, 1).remove(0);
        assert_eq!((frame.width, frame.height, frame.transparent, frame.repeat), (640, 360, true, false));
        assert_eq!(frame.pixels.len(), 640 * 360 * 4);
        let clear = frame.pixels.as_chunks::<4>().0.iter().filter(|p| p[3] == 0).count();
        let inked = frame.pixels.as_chunks::<4>().0.iter().filter(|p| p[3] > 200).count();
        assert!(clear > 640 * 360 / 2, "most of the picture is transparent");
        assert!(inked > 100, "the words are drawn");
        worker.signal_stop();
        worker.join();
    }

    #[test]
    fn a_chroma_feed_is_opaque_and_the_picture_repeats_when_nothing_changes() {
        let (worker, frames) = collect([0, 255, 0, 255], true);
        worker.set_scene(words(""));
        let frames = wait_for(&frames, 2);
        assert!(!frames[0].transparent);
        assert_eq!(&frames[0].pixels[..4], &[0, 255, 0, 255]);
        assert!(frames.iter().skip(1).any(|f| f.repeat), "an idle feed keeps sending its last picture");
        assert!(frames.windows(2).all(|pair| pair[1].seq > pair[0].seq));
        worker.signal_stop();
        worker.join();
    }
}
