use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crossbeam::channel::{Receiver, RecvTimeoutError};

use crate::monitor::Scaler;
use crate::paint::{DrawList, Painter};
use crate::patterns::draw_pattern;
use crate::Gpu;

use super::*;

pub(super) const IDLE_POLL: Duration = Duration::from_millis(16);

pub(super) struct DebugCapture {
    pub(super) dir: std::path::PathBuf,
    pub(super) since: Option<Instant>,
    pub(super) count: u32,
}

impl DebugCapture {
    pub(super) fn from_env() -> Option<Self> {
        let dir = std::path::PathBuf::from(std::env::var_os("MAGI_OUTPUT_CAPTURE")?);
        std::fs::create_dir_all(&dir).ok()?;
        Some(Self { dir, since: None, count: 0 })
    }

    pub(super) fn after_frame(&mut self, id: &str, settled: bool, save: impl FnOnce() -> (Vec<u8>, (u32, u32))) {
        let Some(since) = self.since else { return };
        if !settled && since.elapsed() < Duration::from_secs(5) {
            return;
        }
        self.since = None;
        self.count += 1;
        let (pixels, (w, h)) = save();
        let path = self.dir.join(format!("{id}-{:03}.png", self.count));
        match image::save_buffer(&path, &pixels, w, h, image::ColorType::Rgba8) {
            Ok(()) => log::info!("Captured {}", path.display()),
            Err(e) => log::error!("Saving {}: {e}", path.display()),
        }
    }
}

pub(super) struct Presenter {
    pub(super) id: String,
    pub(super) role: OutputRole,
    pub(super) surface: wgpu::Surface<'static>,
    pub(super) config: wgpu::SurfaceConfiguration,
    pub(super) view_format: wgpu::TextureFormat,
    pub(super) zero_size: bool,
    pub(super) shown: bool,
    pub(super) configured: bool,
}

impl Presenter {
    pub(super) fn new(gpu: &Gpu, id: String, role: OutputRole, surface: wgpu::Surface<'static>, width: u32, height: u32) -> anyhow::Result<Self> {
        let (config, view_format) = surface_config(gpu, &surface, &id, width, height)?;
        Ok(Self { id, role, surface, config, view_format, zero_size: width == 0 || height == 0, shown: false, configured: false })
    }

    pub(super) fn hidden(&self) -> bool {
        self.zero_size || !self.shown
    }

    pub(super) fn configure(&mut self, gpu: &Gpu) -> bool {
        self.configured = configure_surface(gpu, &self.surface, &self.config, &self.id);
        self.configured
    }

    pub(super) fn run(
        mut self,
        resources: &Resources,
        events: Receiver<OutputEvent>,
        pending: &Pending,
        stats: Arc<Mutex<OutputStats>>,
        stall: Option<Duration>,
    ) {
        let gpu = &resources.gpu;
        let label = self.id.clone();
        let mut renderer = Renderer::for_role(self.role);
        let mut painter = Painter::new(&gpu.device, self.view_format);
        let mut scaler: Option<Scaler> = None;
        let mut dirty = true;
        let mut shown_generation = u64::MAX;
        let mut last_present: Option<Instant> = None;
        let mut window_start = Instant::now();
        let mut window_frames = 0u64;
        let mut window_max_ms = 0f64;
        let mut window_dropped = 0u64;
        let mut debug_capture = DebugCapture::from_env();
        let mut reported_loading = false;
        let role = self.role;
        let mut report = |loading: bool| {
            if loading != reported_loading {
                reported_loading = loading;
                if let Some(sink) = resources.status.get() {
                    sink(&label, loading);
                }
            }
        };

        loop {
            let now = Instant::now();
            let activity = renderer.activity(now);
            let idle = self.hidden() || !(dirty || activity.redraw || activity.generation != shown_generation);
            let event = if idle {
                let timeout = if self.hidden() { Duration::from_millis(250) } else { IDLE_POLL };
                match events.recv_timeout(timeout) {
                    Ok(event) => Some(event),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            } else {
                events.try_recv().ok()
            };
            for event in event.into_iter().chain(events.try_iter()) {
                match event {
                    OutputEvent::Wake => {}
                    OutputEvent::Shutdown => {
                        log::info!("{label} output stopped");
                        return;
                    }
                }
            }
            if let Some((width, height)) = pending.size.lock().expect("output size poisoned").take() {
                self.zero_size = width == 0 || height == 0;
                if !self.zero_size {
                    self.config.width = width;
                    self.config.height = height;
                    self.configured = false;
                    last_present = None;
                }
                dirty = true;
            }
            if pending.redraw.swap(false, std::sync::atomic::Ordering::AcqRel) {
                dirty = true;
            }
            let shown = pending.shown.load(std::sync::atomic::Ordering::Acquire);
            if shown != self.shown {
                self.shown = shown;
                self.configured = false;
                last_present = None;
                dirty = true;
            }
            if let Some(scene) = pending.scene.lock().expect("output scene poisoned").take() {
                renderer.set_scene(scene, &resources.media, Instant::now());
                dirty = true;
                if let Some(capture) = &mut debug_capture {
                    capture.since = Some(Instant::now());
                }
            }
            if idle {
                last_present = None;
                if !dirty {
                    continue;
                }
            }
            if self.hidden() {
                report(false);
                continue;
            }
            if !self.configured && !self.configure(gpu) {
                std::thread::sleep(IDLE_POLL);
                continue;
            }

            let (texture, suboptimal) = match self.surface.get_current_texture() {
                wgpu::CurrentSurfaceTexture::Success(texture) => (texture, false),
                wgpu::CurrentSurfaceTexture::Suboptimal(texture) => (texture, true),
                wgpu::CurrentSurfaceTexture::Timeout => continue,
                wgpu::CurrentSurfaceTexture::Occluded => {
                    std::thread::sleep(IDLE_POLL);
                    continue;
                }
                wgpu::CurrentSurfaceTexture::Outdated => {
                    self.record_error(&stats);
                    self.configured = false;
                    continue;
                }
                wgpu::CurrentSurfaceTexture::Lost => {
                    self.record_error(&stats);
                    self.configured = false;
                    std::thread::sleep(IDLE_POLL);
                    continue;
                }
                wgpu::CurrentSurfaceTexture::Validation => {
                    self.record_error(&stats);
                    std::thread::sleep(IDLE_POLL);
                    continue;
                }
            };
            let now = Instant::now();
            let drawing = now;
            let area = crate::fit_aspect((texture.texture.width(), texture.texture.height()), *pending.aspect.lock().expect("output aspect poisoned"));
            let stretch = stretched(area, *pending.canvas.lock().expect("output canvas poisoned"), *pending.aspect.lock().expect("output aspect poisoned"));
            let transform = *pending.transform.lock().expect("output transform poisoned");
            let pattern = pending.pattern.lock().expect("output pattern poisoned").clone();
            let size = stretch.unwrap_or((area[2], area[3]));
            let mut list = if pattern.replaces_scene() {
                DrawList::new()
            } else {
                renderer.frame(&resources.fonts, size, now)
            };
            let mut pattern_overlay = DrawList::new();
            if pattern != OverlayPattern::None {
                if pattern.replaces_scene() {
                    draw_pattern(&resources.fonts, &mut list, size, &pattern);
                } else {
                    draw_pattern(&resources.fonts, &mut pattern_overlay, size, &pattern);
                }
            }
            let activity = renderer.activity(now);
            report(activity.loading);
            shown_generation = activity.generation;
            dirty = false;
            if let Some(capture) = &mut debug_capture {
                let format = self.view_format;
                capture.after_frame(&label, activity.settled, || {
                    (crate::capture::paint_to_rgba(gpu, &mut painter, &resources.fonts, &list, size, format, &mut |_, _, _| {}), size)
                });
            }
            let view = texture.texture.create_view(&wgpu::TextureViewDescriptor { format: Some(self.view_format), ..Default::default() });
            let mut encoder = gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some(&label) });
            let needs_post = stretch.is_some() || !transform.is_identity();
            if needs_post {
                let layout = stretch.unwrap_or((area[2].max(1), area[3].max(1)));
                let scaler = scaler.get_or_insert_with(|| Scaler::new(&gpu.device, self.view_format, self.view_format));
                let source = scaler.source(&gpu.device, layout);
                painter.paint(&gpu.device, &gpu.queue, &resources.fonts, &list, &source, layout, &mut encoder);
                if !pattern.replaces_scene() {
                    renderer.paint_motion(gpu, &mut painter, &resources.fonts, &mut encoder, &source, self.view_format, [0, 0, layout.0, layout.1]);
                }
                scaler.draw_transformed(gpu, &mut encoder, &view, area, transform);
                if !pattern_overlay.is_empty() {
                    painter.clear = None;
                    painter.paint_in(&gpu.device, &gpu.queue, &resources.fonts, &pattern_overlay, &view, area, &mut encoder);
                    painter.clear = Some(wgpu::Color::BLACK);
                }
            } else {
                painter.paint_in(&gpu.device, &gpu.queue, &resources.fonts, &list, &view, area, &mut encoder);
                if !pattern.replaces_scene() {
                    renderer.paint_motion(gpu, &mut painter, &resources.fonts, &mut encoder, &view, self.view_format, area);
                }
                if !pattern_overlay.is_empty() {
                    painter.clear = None;
                    painter.paint_in(&gpu.device, &gpu.queue, &resources.fonts, &pattern_overlay, &view, area, &mut encoder);
                    painter.clear = Some(wgpu::Color::BLACK);
                }
            }
            gpu.queue.submit(Some(encoder.finish()));
            let submitted = Instant::now();
            crate::profile::draw(role).record(submitted - drawing);
            gpu.queue.on_submitted_work_done(move || crate::profile::gpu(role).record(submitted.elapsed()));
            gpu.queue.present(texture);
            if suboptimal {
                self.configure(gpu);
                dirty = true;
            }

            let now = Instant::now();
            let interval_ms = last_present.map(|t| (now - t).as_secs_f64() * 1000.0).unwrap_or(0.0);
            last_present = Some(now);
            window_frames += 1;
            window_max_ms = window_max_ms.max(interval_ms);
            window_dropped += dropped_refreshes(interval_ms);
            if let Ok(mut s) = stats.lock() {
                s.presented += 1;
                s.max_interval_ms = s.max_interval_ms.max(interval_ms);
            }
            if now - window_start >= Duration::from_secs(5) {
                let fps = window_frames as f64 / (now - window_start).as_secs_f64();
                log::info!("{label}: {fps:.1} fps while active, worst interval {window_max_ms:.1} ms, dropped {window_dropped}");
                window_start = now;
                window_frames = 0;
                window_max_ms = 0.0;
                window_dropped = 0;
            }
            if let Some(stall) = stall {
                std::thread::sleep(stall);
            }
        }
    }

    pub(super) fn record_error(&self, stats: &Mutex<OutputStats>) {
        if let Ok(mut s) = stats.lock() {
            s.surface_errors += 1;
        }
    }
}
