use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crossbeam::channel::{bounded, Receiver, RecvTimeoutError, Sender};

use crate::capture::{paint_to_rgba, read_texture};
use crate::monitor::Scaler;
use crate::output::{OutputRole, Renderer, Resources};
use crate::paint::{DrawList, Painter};
use crate::patterns::draw_pattern;
use crate::scene::{OutputTransform, OverlayPattern, Scene};

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const MAX_RENDER_WIDTH: u32 = 1920;
const PREVIEW_WIDTH: u32 = 640;
const SETTLE_LIMIT: Duration = Duration::from_secs(3);
const BUSY_POLL: Duration = Duration::from_millis(50);
const IDLE_POLL: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PreviewTarget {
    Output(String),
    Style,
    ConfidenceStyle,
}

impl PreviewTarget {
    pub fn label(&self) -> &str {
        match self {
            PreviewTarget::Output(id) => id,
            PreviewTarget::Style => "style",
            PreviewTarget::ConfidenceStyle => "confidence-style",
        }
    }

    pub fn follows_monitor(&self) -> bool {
        matches!(self, PreviewTarget::Output(_))
    }

    fn size_key(&self) -> &str {
        match self {
            PreviewTarget::Output(id) => id,
            PreviewTarget::Style => "projection",
            PreviewTarget::ConfidenceStyle => "confidence",
        }
    }

    fn role(&self, roles: &HashMap<String, OutputRole>) -> OutputRole {
        match self {
            PreviewTarget::Output(id) => roles.get(id).copied().unwrap_or(OutputRole::Projection),
            PreviewTarget::Style => OutputRole::Projection,
            PreviewTarget::ConfidenceStyle => OutputRole::Confidence,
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
    roles: HashMap<String, OutputRole>,
    sizes: HashMap<String, (u32, u32)>,
    monitors: HashMap<String, bool>,
    transforms: HashMap<String, OutputTransform>,
    patterns: HashMap<String, OverlayPattern>,
    removed: Vec<String>,
}

pub(crate) struct Previews {
    pending: Arc<Mutex<Pending>>,
    wake: Sender<()>,
    running: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Previews {
    pub fn start(
        resources: Resources,
        roles: HashMap<String, OutputRole>,
        sizes: HashMap<String, (u32, u32)>,
        transforms: HashMap<String, OutputTransform>,
        patterns: HashMap<String, OverlayPattern>,
        sink: SnapshotSink,
    ) -> anyhow::Result<Self> {
        let pending = Arc::new(Mutex::new(Pending {
            scenes: HashMap::new(),
            roles,
            sizes,
            monitors: HashMap::new(),
            transforms,
            patterns,
            removed: Vec::new(),
        }));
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

    pub fn set_role(&self, id: String, role: OutputRole) {
        self.pending.lock().expect("preview poisoned").roles.insert(id, role);
        let _ = self.wake.try_send(());
    }

    pub fn resize(&self, id: String, width: u32, height: u32) {
        self.pending.lock().expect("preview poisoned").sizes.insert(id, (width, height));
        let _ = self.wake.try_send(());
    }

    pub fn set_transform(&self, id: String, transform: OutputTransform) {
        self.pending.lock().expect("preview poisoned").transforms.insert(id, transform);
        let _ = self.wake.try_send(());
    }

    pub fn set_pattern(&self, id: String, pattern: OverlayPattern) {
        self.pending.lock().expect("preview poisoned").patterns.insert(id, pattern);
        let _ = self.wake.try_send(());
    }

    pub fn remove_output(&self, id: String) {
        self.pending.lock().expect("preview poisoned").removed.push(id);
        let _ = self.wake.try_send(());
    }

    pub fn set_monitor_live(&self, id: String, live: bool) {
        self.pending.lock().expect("preview poisoned").monitors.insert(id, live);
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
    role: OutputRole,
    renderer: Renderer,
    has_scene: bool,
    since: Option<Instant>,
    clock: String,
}

fn run(resources: &Resources, pending: &Mutex<Pending>, woken: &Receiver<()>, running: &AtomicBool, sink: &SnapshotSink) {
    let mut painter = Painter::new(&resources.gpu.device, FORMAT);
    let mut scaler: Option<Scaler> = None;
    let mut slots: HashMap<PreviewTarget, Slot> = HashMap::new();
    let mut roles: HashMap<String, OutputRole> = HashMap::new();
    let mut sizes: HashMap<String, (u32, u32)> = HashMap::new();
    let mut transforms: HashMap<String, OutputTransform> = HashMap::new();
    let mut patterns: HashMap<String, OverlayPattern> = HashMap::new();
    let mut live: HashSet<String> = HashSet::new();
    let paused = |target: &PreviewTarget, live: &HashSet<String>| match target {
        PreviewTarget::Output(id) => live.contains(id),
        _ => false,
    };
    while running.load(Ordering::Acquire) {
        let busy = slots.iter().any(|(target, slot)| slot.since.is_some() && !paused(target, &live));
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
            for id in pending.removed.drain(..) {
                roles.remove(&id);
                sizes.remove(&id);
                transforms.remove(&id);
                patterns.remove(&id);
                live.remove(&id);
                slots.remove(&PreviewTarget::Output(id));
            }
            for (id, role) in pending.roles.drain() {
                roles.insert(id, role);
            }
            for (id, size) in pending.sizes.drain() {
                if sizes.insert(id.clone(), size) != Some(size) {
                    for (target, slot) in &mut slots {
                        if target.size_key() == id && slot.has_scene {
                            slot.since = Some(now);
                        }
                    }
                }
            }
            for (id, transform) in pending.transforms.drain() {
                if transforms.insert(id.clone(), transform) != Some(transform) {
                    if let Some(slot) = slots.get_mut(&PreviewTarget::Output(id)) {
                        if slot.has_scene {
                            slot.since = Some(now);
                        }
                    }
                }
            }
            for (id, pattern) in pending.patterns.drain() {
                let changed = patterns.get(&id).cloned().unwrap_or_default() != pattern;
                patterns.insert(id.clone(), pattern);
                if changed {
                    if let Some(slot) = slots.get_mut(&PreviewTarget::Output(id)) {
                        if slot.has_scene {
                            slot.since = Some(now);
                        }
                    }
                }
            }
            for (id, shown) in pending.monitors.drain() {
                if shown {
                    live.insert(id);
                } else {
                    live.remove(&id);
                }
            }
            for (target, scene) in pending.scenes.drain() {
                let role = target.role(&roles);
                let slot = slots.entry(target).or_insert_with(|| Slot {
                    role,
                    renderer: Renderer::for_role(role),
                    has_scene: false,
                    since: None,
                    clock: String::new(),
                });
                if slot.role != role {
                    slot.role = role;
                    slot.renderer = Renderer::for_role(role);
                }
                slot.renderer.set_scene(scene, &resources.media, now);
                slot.has_scene = true;
                slot.since = Some(now);
            }
        }
        let clock = chrono::Local::now().format("%H:%M").to_string();
        for (target, slot) in &mut slots {
            if slot.role == OutputRole::Confidence && target.follows_monitor() && slot.has_scene && slot.since.is_none() && slot.clock != clock && !paused(target, &live) {
                slot.since = Some(now);
            }
        }
        for (target, slot) in &mut slots {
            let Some(since) = slot.since else { continue };
            if paused(target, &live) {
                continue;
            }
            let (width, height) = sizes.get(target.size_key()).copied().filter(|&(w, h)| w > 0 && h > 0).unwrap_or((1920, 1080));
            let size = render_size(width, height);
            let pattern = match target {
                PreviewTarget::Output(id) => patterns.get(id).cloned().unwrap_or_default(),
                _ => OverlayPattern::None,
            };
            let transform = match target {
                PreviewTarget::Output(id) => transforms.get(id).copied().unwrap_or_default(),
                _ => OutputTransform::default(),
            };
            let mut list = if pattern.replaces_scene() {
                DrawList::new()
            } else {
                slot.renderer.frame(&resources.fonts, size, now)
            };
            if !pattern.replaces_scene() && !slot.renderer.activity(now).settled && since.elapsed() < SETTLE_LIMIT {
                continue;
            }
            slot.since = None;
            slot.clock = clock.clone();
            let mut overlay = DrawList::new();
            if pattern != OverlayPattern::None {
                if pattern.replaces_scene() {
                    draw_pattern(&resources.fonts, &mut list, size, &pattern);
                } else {
                    draw_pattern(&resources.fonts, &mut overlay, size, &pattern);
                }
            }
            let renderer = &mut slot.renderer;
            let pixels = if transform.is_identity() && overlay.is_empty() {
                paint_to_rgba(&resources.gpu, &mut painter, &resources.fonts, &list, size, FORMAT, &mut |painter, encoder, view| {
                    if !pattern.replaces_scene() {
                        renderer.paint_motion(&resources.gpu, painter, &resources.fonts, encoder, view, FORMAT, [0, 0, size.0, size.1]);
                    }
                })
            } else {
                let scaler = scaler.get_or_insert_with(|| Scaler::new(&resources.gpu.device, FORMAT, FORMAT));
                render_transformed_rgba(&resources.gpu, &mut painter, scaler, &resources.fonts, renderer, &list, &overlay, size, transform, pattern.replaces_scene())
            };
            match encode(pixels, size) {
                Ok(snapshot) => sink(target.clone(), snapshot),
                Err(e) => log::error!("Encoding the {} preview: {e:#}", target.label()),
            }
        }
    }
}

fn render_transformed_rgba(
    gpu: &crate::Gpu,
    painter: &mut Painter,
    scaler: &mut Scaler,
    fonts: &Arc<crate::text::Fonts>,
    renderer: &mut Renderer,
    list: &DrawList,
    overlay: &DrawList,
    size: (u32, u32),
    transform: OutputTransform,
    replaces_scene: bool,
) -> Vec<u8> {
    let source = scaler.source(&gpu.device, size);
    let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Preview post"),
        size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("Preview post") });
    painter.paint(&gpu.device, &gpu.queue, fonts, list, &source, size, &mut encoder);
    if !replaces_scene {
        renderer.paint_motion(gpu, painter, fonts, &mut encoder, &source, FORMAT, [0, 0, size.0, size.1]);
    }
    scaler.draw_transformed(gpu, &mut encoder, &view, [0, 0, size.0, size.1], transform);
    if !overlay.is_empty() {
        painter.clear = None;
        painter.paint_in(&gpu.device, &gpu.queue, fonts, overlay, &view, [0, 0, size.0, size.1], &mut encoder);
        painter.clear = Some(wgpu::Color::BLACK);
    }
    gpu.queue.submit(Some(encoder.finish()));
    read_texture(gpu, &target, size)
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
        let roles = HashMap::from([("projection".into(), OutputRole::Projection)]);
        let sizes = HashMap::from([("projection".into(), (1920, 1080))]);
        let previews = Previews::start(resources, roles, sizes, HashMap::new(), HashMap::new(), sink).expect("start previews");
        let scene = |text: &str| Scene::Main(MainScene { text: text.into(), transition_ms: 250.0, ..Default::default() });

        previews.set_scene(PreviewTarget::Output("projection".into()), scene("One"));
        previews.set_scene(PreviewTarget::Output("projection".into()), scene("Two"));
        let (target, snapshot) = received.recv_timeout(Duration::from_secs(5)).expect("a preview");
        assert_eq!((target, snapshot.width, snapshot.height), (PreviewTarget::Output("projection".into()), 640, 360));
        assert_eq!(&snapshot.jpeg[..2], &[0xFF, 0xD8], "JPEG data");
        assert!(received.recv_timeout(Duration::from_millis(500)).is_err(), "only the latest scene is previewed");

        previews.resize("projection".into(), 1440, 1080);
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
        let roles = HashMap::from([("projection".into(), OutputRole::Projection)]);
        let sizes = HashMap::from([("projection".into(), (1920, 1080))]);
        let previews = Previews::start(resources, roles, sizes, HashMap::new(), HashMap::new(), sink).expect("start previews");
        let scene = |text: &str| Scene::Main(MainScene { text: text.into(), transition_ms: 0.0, ..Default::default() });

        previews.set_monitor_live("projection".into(), true);
        previews.set_scene(PreviewTarget::Output("projection".into()), scene("Behind the monitor"));
        previews.set_scene(PreviewTarget::Style, scene("Sample"));
        assert_eq!(received.recv_timeout(Duration::from_secs(5)).expect("a style preview").0, PreviewTarget::Style);
        assert!(received.recv_timeout(Duration::from_millis(500)).is_err(), "no projection preview while its monitor is live");

        previews.set_monitor_live("projection".into(), false);
        assert_eq!(received.recv_timeout(Duration::from_secs(5)).expect("a preview once hidden").0, PreviewTarget::Output("projection".into()));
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
        let roles = HashMap::from([("projection".into(), OutputRole::Projection)]);
        let sizes = HashMap::from([("projection".into(), (1280, 720))]);
        let previews = Previews::start(resources, roles, sizes, HashMap::new(), HashMap::new(), sink).expect("start previews");
        let template = motion::presets::all().into_iter().next().expect("a preset");
        let fields = [("line".to_string(), "Amazing grace how sweet".to_string())].into_iter().collect();
        let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("clock").as_millis() as i64 - 10_000;
        let input = crate::scene::MotionSceneInput { template, region: motion::Region::In, region_started_ms: started, preview_time: None, fields, out_at_ms: None, effects: Default::default() };
        previews.set_scene(PreviewTarget::Output("projection".into()), Scene::Main(MainScene { motion: Some(input), ..Default::default() }));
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
