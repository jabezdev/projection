use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crossbeam::channel::{bounded, Receiver, RecvTimeoutError, Sender};

use crate::capture::paint_to_rgba;
use crate::output::{OutputRole, Renderer, Resources};
use crate::paint::Painter;
use crate::scene::Scene;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const MAX_RENDER_WIDTH: u32 = 1920;
const PREVIEW_WIDTH: u32 = 640;
const SETTLE_LIMIT: Duration = Duration::from_secs(3);
const BUSY_POLL: Duration = Duration::from_millis(50);
const IDLE_POLL: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PreviewTarget {
    Projection,
    Confidence,
    Style,
    ConfidenceStyle,
}

impl PreviewTarget {
    pub fn label(self) -> &'static str {
        match self {
            PreviewTarget::Projection => "projection",
            PreviewTarget::Confidence => "confidence",
            PreviewTarget::Style => "style",
            PreviewTarget::ConfidenceStyle => "confidence-style",
        }
    }

    fn follows_monitor(self) -> bool {
        matches!(self, PreviewTarget::Projection | PreviewTarget::Confidence)
    }

    fn role(self) -> OutputRole {
        match self {
            PreviewTarget::Confidence | PreviewTarget::ConfidenceStyle => OutputRole::Confidence,
            PreviewTarget::Projection | PreviewTarget::Style => OutputRole::Projection,
        }
    }
}

pub struct Snapshot {
    pub width: u32,
    pub height: u32,
    pub jpeg: Vec<u8>,
}

pub type SnapshotSink = Box<dyn Fn(PreviewTarget, Snapshot) + Send>;

#[derive(Default)]
struct Pending {
    scenes: HashMap<PreviewTarget, Scene>,
    sizes: HashMap<OutputRole, (u32, u32)>,
    monitors: HashMap<OutputRole, bool>,
}

pub(crate) struct Previews {
    pending: Arc<Mutex<Pending>>,
    wake: Sender<()>,
    running: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Previews {
    pub fn start(resources: Resources, sizes: HashMap<OutputRole, (u32, u32)>, sink: SnapshotSink) -> anyhow::Result<Self> {
        let pending = Arc::new(Mutex::new(Pending { scenes: HashMap::new(), sizes, monitors: HashMap::new() }));
        let (wake, woken) = bounded(1);
        let running = Arc::new(AtomicBool::new(true));
        let thread = {
            let (pending, running) = (pending.clone(), running.clone());
            std::thread::Builder::new()
                .name("output-previews".into())
                .spawn(move || run(&resources, &pending, &woken, &running, &sink))?
        };
        Ok(Self { pending, wake, running, thread: Some(thread) })
    }

    pub fn set_scene(&self, target: PreviewTarget, scene: Scene) {
        self.pending.lock().expect("preview poisoned").scenes.insert(target, scene);
        let _ = self.wake.try_send(());
    }

    pub fn resize(&self, role: OutputRole, width: u32, height: u32) {
        self.pending.lock().expect("preview poisoned").sizes.insert(role, (width, height));
        let _ = self.wake.try_send(());
    }

    pub fn set_monitor_live(&self, role: OutputRole, live: bool) {
        self.pending.lock().expect("preview poisoned").monitors.insert(role, live);
        let _ = self.wake.try_send(());
    }

    pub fn stop(mut self) {
        self.running.store(false, Ordering::Release);
        let _ = self.wake.try_send(());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

struct Slot {
    renderer: Renderer,
    has_scene: bool,
    since: Option<Instant>,
    clock: String,
}

fn run(resources: &Resources, pending: &Mutex<Pending>, woken: &Receiver<()>, running: &AtomicBool, sink: &SnapshotSink) {
    let mut painter = Painter::new(&resources.gpu.device, FORMAT);
    let mut slots: HashMap<PreviewTarget, Slot> = HashMap::new();
    let mut sizes: HashMap<OutputRole, (u32, u32)> = HashMap::new();
    let mut live: HashSet<OutputRole> = HashSet::new();
    let paused = |target: PreviewTarget, live: &HashSet<OutputRole>| target.follows_monitor() && live.contains(&target.role());
    while running.load(Ordering::Acquire) {
        let busy = slots.iter().any(|(target, slot)| slot.since.is_some() && !paused(*target, &live));
        match woken.recv_timeout(if busy { BUSY_POLL } else { IDLE_POLL }) {
            Ok(()) | Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if !running.load(Ordering::Acquire) {
            return;
        }
        let now = Instant::now();
        {
            let mut pending = pending.lock().expect("preview poisoned");
            for (role, size) in pending.sizes.drain() {
                if sizes.insert(role, size) != Some(size) {
                    for (target, slot) in &mut slots {
                        if target.role() == role && slot.has_scene {
                            slot.since = Some(now);
                        }
                    }
                }
            }
            for (role, shown) in pending.monitors.drain() {
                if shown {
                    live.insert(role);
                } else {
                    live.remove(&role);
                }
            }
            for (target, scene) in pending.scenes.drain() {
                let slot = slots.entry(target).or_insert_with(|| Slot {
                    renderer: Renderer::for_role(target.role()),
                    has_scene: false,
                    since: None,
                    clock: String::new(),
                });
                slot.renderer.set_scene(scene, &resources.media, now);
                slot.has_scene = true;
                slot.since = Some(now);
            }
        }
        let clock = chrono::Local::now().format("%H:%M").to_string();
        for (target, slot) in &mut slots {
            if *target == PreviewTarget::Confidence && slot.has_scene && slot.since.is_none() && slot.clock != clock && !paused(*target, &live) {
                slot.since = Some(now);
            }
        }
        for (target, slot) in &mut slots {
            let Some(since) = slot.since else { continue };
            if paused(*target, &live) {
                continue;
            }
            let Some(&(width, height)) = sizes.get(&target.role()).filter(|(w, h)| *w > 0 && *h > 0) else { continue };
            let size = render_size(width, height);
            let list = slot.renderer.frame(&resources.fonts, size, now);
            if !slot.renderer.activity(now).settled && since.elapsed() < SETTLE_LIMIT {
                continue;
            }
            slot.since = None;
            slot.clock = clock.clone();
            let renderer = &mut slot.renderer;
            let pixels = paint_to_rgba(&resources.gpu, &mut painter, &resources.fonts, &list, size, FORMAT, &mut |painter, encoder, view| {
                renderer.paint_motion(&resources.gpu, painter, &resources.fonts, encoder, view, FORMAT, [0, 0, size.0, size.1])
            });
            match encode(pixels, size) {
                Ok(snapshot) => sink(*target, snapshot),
                Err(e) => log::error!("Encoding the {} preview: {e:#}", target.label()),
            }
        }
    }
}

fn render_size(width: u32, height: u32) -> (u32, u32) {
    if width <= MAX_RENDER_WIDTH {
        return (width, height);
    }
    let height = (u64::from(height) * u64::from(MAX_RENDER_WIDTH) / u64::from(width)).max(1) as u32;
    (MAX_RENDER_WIDTH, height)
}

fn encode(pixels: Vec<u8>, (width, height): (u32, u32)) -> anyhow::Result<Snapshot> {
    let image = image::RgbaImage::from_raw(width, height, pixels).ok_or_else(|| anyhow::anyhow!("preview size mismatch"))?;
    let image = image::DynamicImage::ImageRgba8(image).to_rgb8();
    let image = if width > PREVIEW_WIDTH {
        let scaled_height = (u64::from(height) * u64::from(PREVIEW_WIDTH) / u64::from(width)).max(1) as u32;
        image::imageops::resize(&image, PREVIEW_WIDTH, scaled_height, image::imageops::FilterType::Triangle)
    } else {
        image
    };
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 85).encode_image(&image)?;
    Ok(Snapshot { width: image.width(), height: image.height(), jpeg })
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::media::MediaTextures;
    use crate::scene::MainScene;
    use crate::text::Fonts;
    use crate::Gpu;

    #[test]
    fn previews_each_settled_scene_and_follow_output_resizes() {
        let gpu = Arc::new(Gpu::headless().expect("headless GPU"));
        let resources = Resources { gpu: gpu.clone(), fonts: Fonts::load(), media: MediaTextures::new(gpu), status: Arc::default() };
        let (sent, received) = crossbeam::channel::unbounded();
        let sink: SnapshotSink = Box::new(move |target, snapshot| {
            let _ = sent.send((target, snapshot));
        });
        let sizes = HashMap::from([(OutputRole::Projection, (1920, 1080))]);
        let previews = Previews::start(resources, sizes, sink).expect("start previews");
        let scene = |text: &str| Scene::Main(MainScene { text: text.into(), transition_ms: 250.0, ..Default::default() });

        previews.set_scene(PreviewTarget::Projection, scene("One"));
        previews.set_scene(PreviewTarget::Projection, scene("Two"));
        let (target, snapshot) = received.recv_timeout(Duration::from_secs(5)).expect("a preview");
        assert_eq!((target, snapshot.width, snapshot.height), (PreviewTarget::Projection, 640, 360));
        assert_eq!(&snapshot.jpeg[..2], &[0xFF, 0xD8], "JPEG data");
        assert!(received.recv_timeout(Duration::from_millis(500)).is_err(), "only the latest scene is previewed");

        previews.resize(OutputRole::Projection, 1440, 1080);
        let (_, snapshot) = received.recv_timeout(Duration::from_secs(5)).expect("a preview after resize");
        assert_eq!((snapshot.width, snapshot.height), (640, 480));

        previews.set_scene(PreviewTarget::Style, scene("Sample"));
        assert_eq!(received.recv_timeout(Duration::from_secs(5)).expect("a style preview").0, PreviewTarget::Style);
        previews.stop();
    }

    #[test]
    fn live_monitors_pause_their_previews_until_hidden() {
        let gpu = Arc::new(Gpu::headless().expect("headless GPU"));
        let resources = Resources { gpu: gpu.clone(), fonts: Fonts::load(), media: MediaTextures::new(gpu), status: Arc::default() };
        let (sent, received) = crossbeam::channel::unbounded();
        let sink: SnapshotSink = Box::new(move |target, snapshot| {
            let _ = sent.send((target, snapshot));
        });
        let sizes = HashMap::from([(OutputRole::Projection, (1920, 1080))]);
        let previews = Previews::start(resources, sizes, sink).expect("start previews");
        let scene = |text: &str| Scene::Main(MainScene { text: text.into(), transition_ms: 0.0, ..Default::default() });

        previews.set_monitor_live(OutputRole::Projection, true);
        previews.set_scene(PreviewTarget::Projection, scene("Behind the monitor"));
        previews.set_scene(PreviewTarget::Style, scene("Sample"));
        assert_eq!(received.recv_timeout(Duration::from_secs(5)).expect("a style preview").0, PreviewTarget::Style);
        assert!(received.recv_timeout(Duration::from_millis(500)).is_err(), "no projection preview while its monitor is live");

        previews.set_monitor_live(OutputRole::Projection, false);
        assert_eq!(received.recv_timeout(Duration::from_secs(5)).expect("a preview once hidden").0, PreviewTarget::Projection);
        previews.stop();
    }

    #[test]
    fn projection_previews_include_the_live_motion_theme() {
        let gpu = Arc::new(Gpu::headless().expect("headless GPU"));
        let resources = Resources { gpu: gpu.clone(), fonts: Fonts::load(), media: MediaTextures::new(gpu), status: Arc::default() };
        let (sent, received) = crossbeam::channel::unbounded();
        let sink: SnapshotSink = Box::new(move |target, snapshot| {
            let _ = sent.send((target, snapshot));
        });
        let sizes = HashMap::from([(OutputRole::Projection, (1280, 720))]);
        let previews = Previews::start(resources, sizes, sink).expect("start previews");
        let template = motion::presets::all().into_iter().next().expect("a preset");
        let fields = [("line".to_string(), "Amazing grace how sweet".to_string())].into_iter().collect();
        let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("clock").as_millis() as i64 - 10_000;
        let input = crate::scene::MotionSceneInput { template, region: motion::Region::In, region_started_ms: started, preview_time: None, fields, out_at_ms: None, effects: Default::default() };
        previews.set_scene(PreviewTarget::Projection, Scene::Main(MainScene { motion: Some(input), ..Default::default() }));
        let (_, snapshot) = received.recv_timeout(Duration::from_secs(5)).expect("a preview");
        let image = image::load_from_memory(&snapshot.jpeg).expect("decodes").to_rgb8();
        assert!(image.pixels().filter(|p| p.0.iter().any(|c| *c > 80)).count() > 100, "motion text in the preview");
        previews.stop();
    }

    #[test]
    fn renders_at_output_size_up_to_1080p_width() {
        assert_eq!(render_size(1280, 720), (1280, 720));
        assert_eq!(render_size(3840, 2160), (1920, 1080));
        assert_eq!(render_size(3840, 1), (1920, 1));
    }
}
