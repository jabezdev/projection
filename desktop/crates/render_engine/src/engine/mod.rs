use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use anyhow::Context;

use crate::*;

mod feeds;
mod scenes;
mod windows;

pub use windows::fit_aspect;
use windows::*;

pub struct OutputSpec {
    pub id: String,
    pub role: OutputRole,
    pub target: Box<dyn wgpu::DisplayAndWindowHandle + 'static>,
    pub width: u32,
    pub height: u32,
    pub stall: Option<std::time::Duration>,
}

pub const FRAME_CAPACITY: (u32, u32) = (1920, 1080);

pub struct RenderEngine {
    gpu: Arc<Gpu>,
    media: Arc<MediaTextures>,
    outputs: Mutex<HashMap<String, OutputWorker>>,
    roles: Mutex<HashMap<String, OutputRole>>,
    scenes: Mutex<HashMap<String, Scene>>,
    pump: Option<FramePump>,
    resources: Resources,
    sizes: Mutex<HashMap<String, (u32, u32)>>,
    aspects: Mutex<HashMap<String, (u32, u32)>>,
    canvases: Mutex<HashMap<String, (u32, u32)>>,
    transforms: Mutex<HashMap<String, OutputTransform>>,
    patterns: Mutex<HashMap<String, OverlayPattern>>,
    previews: Mutex<Option<Previews>>,
    monitors: Mutex<HashMap<String, MonitorWorker>>,
    feeds: Mutex<HashMap<String, FeedWorker>>,
    preloads: Mutex<HashSet<String>>,
}

impl RenderEngine {
    pub fn start(specs: Vec<OutputSpec>, frames: Arc<dyn VideoFrames>) -> anyhow::Result<Self> {
        anyhow::ensure!(!specs.is_empty(), "At least one output is required");
        let fonts = Fonts::load();
        let instance = new_instance();

        let mut surfaces = Vec::with_capacity(specs.len());
        for spec in specs {
            let surface = instance
                .create_surface(wgpu::SurfaceTarget::DisplayAndWindow(spec.target))
                .with_context(|| format!("Creating {} surface", spec.id))?;
            surfaces.push((spec.id, spec.role, surface, spec.width, spec.height, spec.stall));
        }

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surfaces[0].2),
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .context("No GPU adapter can present to the projection output")?;
        for (id, _, surface, ..) in &surfaces {
            anyhow::ensure!(
                adapter.is_surface_supported(surface),
                "The {id} display is not supported by the selected GPU"
            );
        }
        let gpu = Arc::new(Gpu::open(instance, adapter)?);
        let media = MediaTextures::new(gpu.clone());
        let pump = FramePump::start(gpu.clone(), media.clone(), frames)?;
        let resources = Resources { gpu: gpu.clone(), fonts, media: media.clone(), status: Arc::default() };
        let mut outputs = HashMap::new();
        let mut roles = HashMap::new();
        let mut sizes = HashMap::new();
        for (id, role, surface, width, height, stall) in surfaces {
            let worker = OutputWorker::spawn(resources.clone(), id.clone(), role, surface, width, height, stall)?;
            outputs.insert(id.clone(), worker);
            roles.insert(id.clone(), role);
            sizes.insert(id, (width, height));
        }
        Ok(Self {
            gpu,
            media,
            outputs: Mutex::new(outputs),
            roles: Mutex::new(roles),
            scenes: Mutex::default(),
            pump: Some(pump),
            resources,
            sizes: Mutex::new(sizes),
            aspects: Mutex::default(),
            canvases: Mutex::default(),
            transforms: Mutex::default(),
            patterns: Mutex::default(),
            previews: Mutex::default(),
            monitors: Mutex::default(),
            feeds: Mutex::default(),
            preloads: Mutex::default(),
        })
    }

    pub fn add_output(&self, spec: OutputSpec) -> anyhow::Result<()> {
        let surface = self
            .gpu
            .instance
            .create_surface(wgpu::SurfaceTarget::DisplayAndWindow(spec.target))
            .with_context(|| format!("Creating {} surface", spec.id))?;
        anyhow::ensure!(
            self.gpu.adapter.is_surface_supported(&surface),
            "The {} display is not supported by the selected GPU",
            spec.id
        );
        let worker = OutputWorker::spawn(self.resources.clone(), spec.id.clone(), spec.role, surface, spec.width, spec.height, spec.stall)?;
        if let Some(scene) = self.scenes.lock().expect("scenes poisoned").get(&spec.id).cloned() {
            worker.set_scene(scene);
        }
        if let Some(transform) = self.transforms.lock().expect("transforms poisoned").get(&spec.id).copied() {
            worker.set_transform(transform);
        }
        if let Some(pattern) = self.patterns.lock().expect("patterns poisoned").get(&spec.id).cloned() {
            worker.set_pattern(pattern);
        }
        self.roles.lock().expect("roles poisoned").insert(spec.id.clone(), spec.role);
        self.sizes.lock().expect("sizes poisoned").insert(spec.id.clone(), (spec.width, spec.height));
        if let Some(old) = self.outputs.lock().expect("outputs poisoned").insert(spec.id.clone(), worker) {
            old.signal_stop();
            old.join();
        }
        if let Some(previews) = self.previews.lock().expect("previews poisoned").as_ref() {
            previews.set_role(spec.id.clone(), spec.role);
            previews.resize(spec.id, spec.width, spec.height);
        }
        Ok(())
    }

    pub fn remove_output(&self, id: &str) {
        if let Some(worker) = self.outputs.lock().expect("outputs poisoned").remove(id) {
            worker.signal_stop();
            worker.join();
        }
        self.remove_feed(id);
        if let Some(monitor) = self.monitors.lock().expect("monitors poisoned").remove(id) {
            monitor.signal_stop();
            monitor.join();
        }
        self.roles.lock().expect("roles poisoned").remove(id);
        self.sizes.lock().expect("sizes poisoned").remove(id);
        self.aspects.lock().expect("aspects poisoned").remove(id);
        self.canvases.lock().expect("canvases poisoned").remove(id);
        self.transforms.lock().expect("transforms poisoned").remove(id);
        self.patterns.lock().expect("patterns poisoned").remove(id);
        let mut scenes = self.scenes.lock().expect("scenes poisoned");
        scenes.remove(id);
        self.retain_media(&scenes);
        drop(scenes);
        if let Some(previews) = self.previews.lock().expect("previews poisoned").as_ref() {
            previews.remove_output(id.to_string());
        }
    }

    pub fn shutdown(&mut self) {
        if let Some(previews) = self.previews.lock().ok().and_then(|mut p| p.take()) {
            previews.stop();
        }
        let monitors: Vec<_> = self.monitors.lock().map(|mut m| m.drain().map(|(_, w)| w).collect()).unwrap_or_default();
        for monitor in &monitors {
            monitor.signal_stop();
        }
        for monitor in monitors {
            monitor.join();
        }
        if let Some(pump) = self.pump.take() {
            pump.stop();
        }
        let feeds: Vec<_> = self.feeds.lock().map(|mut f| f.drain().map(|(_, w)| w).collect()).unwrap_or_default();
        for feed in &feeds {
            feed.signal_stop();
        }
        for feed in feeds {
            feed.join();
        }
        let workers: Vec<_> = self.outputs.lock().map(|mut o| o.drain().map(|(_, w)| w).collect()).unwrap_or_default();
        for worker in &workers {
            worker.signal_stop();
        }
        for worker in workers {
            worker.join();
        }
    }
}

impl Drop for RenderEngine {
    fn drop(&mut self) {
        self.shutdown();
    }
}
