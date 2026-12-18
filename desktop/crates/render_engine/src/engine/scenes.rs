use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use anyhow::Context;

use super::*;

impl RenderEngine {
    pub fn start_previews(&self, sink: SnapshotSink) -> anyhow::Result<()> {
        let aspects = self.aspects.lock().expect("aspects poisoned").clone();
        let roles = self.roles.lock().expect("roles poisoned").clone();
        let transforms = self.transforms.lock().expect("transforms poisoned").clone();
        let patterns = self.patterns.lock().expect("patterns poisoned").clone();
        let sizes = self
            .sizes
            .lock()
            .expect("sizes poisoned")
            .iter()
            .map(|(id, &size)| {
                let [_, _, width, height] = fit_aspect(size, aspects.get(id).copied());
                (id.clone(), (width, height))
            })
            .collect();
        let previews = Previews::start(self.resources.clone(), roles, sizes, transforms, patterns, sink)?;
        for (id, scene) in self.scenes.lock().expect("scenes poisoned").iter() {
            previews.set_scene(preview_target(id), scene.clone());
        }
        *self.previews.lock().expect("previews poisoned") = Some(previews);
        Ok(())
    }

    pub fn on_status(&self, sink: StatusSink) {
        let _ = self.resources.status.set(sink);
    }

    pub fn add_monitor(&self, spec: MonitorSpec) -> anyhow::Result<()> {
        let id = spec.id;
        let role = spec.role;
        let surface = self
            .gpu
            .instance
            .create_surface(wgpu::SurfaceTarget::DisplayAndWindow(spec.target))
            .with_context(|| format!("Creating the {id} monitor surface"))?;
        anyhow::ensure!(self.gpu.adapter.is_surface_supported(&surface), "The operator display is not supported by the output GPU");
        let scene = self.scenes.lock().expect("scenes poisoned").get(&id).cloned();
        let transform = self.transforms.lock().expect("transforms poisoned").get(&id).copied().unwrap_or_default();
        let pattern = self.patterns.lock().expect("patterns poisoned").get(&id).cloned().unwrap_or_default();
        let worker = MonitorWorker::spawn(self.resources.clone(), id.clone(), role, surface, self.content_size(&id), scene, transform, pattern)?;
        if let Some(old) = self.monitors.lock().expect("monitors poisoned").insert(id, worker) {
            old.signal_stop();
            old.join();
        }
        Ok(())
    }

    pub fn set_monitor(&self, id: &str, size: Option<(u32, u32)>) {
        let placed = {
            let monitors = self.monitors.lock().expect("monitors poisoned");
            let Some(monitor) = monitors.get(id) else { return };
            monitor.set_surface(size);
            size.is_some_and(|(width, height)| width > 0 && height > 0)
        };
        if let Some(previews) = self.previews.lock().expect("previews poisoned").as_ref() {
            previews.set_monitor_live(id.to_string(), placed);
        }
    }

    pub fn has_monitor(&self, id: &str) -> bool {
        self.monitors.lock().expect("monitors poisoned").contains_key(id)
    }

    pub(super) fn content_size(&self, id: &str) -> (u32, u32) {
        let canvas = self.canvases.lock().expect("canvases poisoned").get(id).copied();
        let size = canvas.or_else(|| self.sizes.lock().expect("sizes poisoned").get(id).copied()).unwrap_or((1920, 1080));
        let aspect = self.aspects.lock().expect("aspects poisoned").get(id).copied();
        let [_, _, width, height] = fit_aspect(size, aspect);
        (width, height)
    }

    pub fn preview_style(&self, scene: Scene) {
        let target = match scene {
            Scene::Main(_) => PreviewTarget::Style,
            Scene::Confidence(_) => PreviewTarget::ConfidenceStyle,
        };
        if let Some(previews) = self.previews.lock().expect("previews poisoned").as_ref() {
            previews.set_scene(target, scene);
        }
    }

    pub fn fonts(&self) -> Arc<crate::text::Fonts> {
        self.resources.fonts.clone()
    }

    pub fn gpu(&self) -> &Arc<Gpu> {
        &self.gpu
    }

    pub fn set_scene(&self, id: &str, scene: Scene) {
        let role = OutputRole::for_scene(&scene);
        self.roles.lock().expect("roles poisoned").insert(id.to_string(), role);
        let mut scenes = self.scenes.lock().expect("scenes poisoned");
        scenes.insert(id.to_string(), scene.clone());
        self.retain_media(&scenes);
        drop(scenes);
        if let Some(previews) = self.previews.lock().expect("previews poisoned").as_ref() {
            previews.set_role(id.to_string(), role);
            previews.set_scene(preview_target(id), scene.clone());
        }
        if let Some(monitor) = self.monitors.lock().expect("monitors poisoned").get(id) {
            monitor.set_scene(scene.clone());
        }
        if let Some(feed) = self.feeds.lock().expect("feeds poisoned").get(id) {
            feed.set_scene(scene.clone());
        }
        if let Some(worker) = self.outputs.lock().expect("outputs poisoned").get(id) {
            worker.set_scene(scene);
        }
    }

    pub fn preload(&self, images: &[String]) {
        let wanted: HashSet<String> = images.iter().cloned().collect();
        let mut preloads = self.preloads.lock().expect("preloads poisoned");
        if *preloads == wanted {
            return;
        }
        for path in &wanted {
            self.media.image(path);
        }
        *preloads = wanted;
        drop(preloads);
        let scenes = self.scenes.lock().expect("scenes poisoned");
        self.retain_media(&scenes);
    }

    pub(super) fn retain_media(&self, scenes: &HashMap<String, Scene>) {
        let (mut videos, mut images) = (HashSet::new(), self.preloads.lock().expect("preloads poisoned").clone());
        for scene in scenes.values() {
            for source in scene_sources(scene) {
                match source {
                    MediaSource::Video(key) => videos.insert(key),
                    MediaSource::Image(path) => images.insert(path),
                };
            }
        }
        self.media.retain(&videos, &images);
    }
}

pub(super) fn scene_sources(scene: &Scene) -> Vec<MediaSource> {
    match scene {
        Scene::Main(main) => main
            .background
            .iter()
            .map(|layer| layer.source.clone())
            .chain(main.logo.clone().filter(|_| main.display == Display::Logo))
            .collect(),
        Scene::Confidence(confidence) => confidence.media.iter().map(|layer| layer.source.clone()).collect(),
    }
}
