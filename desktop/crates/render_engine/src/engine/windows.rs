use super::*;

impl RenderEngine {
    pub fn resize(&self, id: &str, width: u32, height: u32) {
        self.sizes.lock().expect("sizes poisoned").insert(id.to_string(), (width, height));
        self.resize_preview(id);
        if let Some(worker) = self.outputs.lock().expect("outputs poisoned").get(id) {
            worker.resize(width, height);
        }
    }

    pub fn set_aspect(&self, id: &str, aspect: Option<(u32, u32)>) {
        let mut aspects = self.aspects.lock().expect("aspects poisoned");
        match aspect {
            Some(aspect) => aspects.insert(id.to_string(), aspect),
            None => aspects.remove(id),
        };
        drop(aspects);
        self.resize_preview(id);
        if let Some(worker) = self.outputs.lock().expect("outputs poisoned").get(id) {
            worker.set_aspect(aspect);
        }
    }

    pub fn set_canvas(&self, id: &str, canvas: Option<(u32, u32)>) {
        let mut canvases = self.canvases.lock().expect("canvases poisoned");
        match canvas {
            Some(canvas) => canvases.insert(id.to_string(), canvas),
            None => canvases.remove(id),
        };
        drop(canvases);
        self.resize_preview(id);
        if let Some(worker) = self.outputs.lock().expect("outputs poisoned").get(id) {
            worker.set_canvas(canvas);
        }
    }

    pub fn set_transform(&self, id: &str, transform: OutputTransform) {
        self.transforms.lock().expect("transforms poisoned").insert(id.to_string(), transform);
        if let Some(worker) = self.outputs.lock().expect("outputs poisoned").get(id) {
            worker.set_transform(transform);
        }
        if let Some(monitor) = self.monitors.lock().expect("monitors poisoned").get(id) {
            monitor.set_transform(transform);
        }
        if let Some(previews) = self.previews.lock().expect("previews poisoned").as_ref() {
            previews.set_transform(id.to_string(), transform);
        }
    }

    pub fn set_pattern(&self, id: &str, pattern: OverlayPattern) {
        self.patterns.lock().expect("patterns poisoned").insert(id.to_string(), pattern.clone());
        if let Some(worker) = self.outputs.lock().expect("outputs poisoned").get(id) {
            worker.set_pattern(pattern.clone());
        }
        if let Some(monitor) = self.monitors.lock().expect("monitors poisoned").get(id) {
            monitor.set_pattern(pattern.clone());
        }
        if let Some(previews) = self.previews.lock().expect("previews poisoned").as_ref() {
            previews.set_pattern(id.to_string(), pattern);
        }
    }

    pub fn canvas_size(&self, id: &str) -> Option<(u32, u32)> {
        let placed = self.canvases.lock().expect("canvases poisoned").contains_key(id);
        placed.then(|| self.content_size(id))
    }

    pub fn set_shown(&self, id: &str, shown: bool) {
        if let Some(worker) = self.outputs.lock().expect("outputs poisoned").get(id) {
            worker.set_shown(shown);
        }
    }

    pub(super) fn resize_preview(&self, id: &str) {
        if !self.sizes.lock().expect("sizes poisoned").contains_key(id) {
            return;
        }
        let (width, height) = self.content_size(id);
        if let Some(monitor) = self.monitors.lock().expect("monitors poisoned").get(id) {
            monitor.set_content_size((width, height));
        }
        if let Some(previews) = self.previews.lock().expect("previews poisoned").as_ref() {
            previews.resize(id.to_string(), width, height);
        }
    }

    pub fn redraw(&self, id: &str) {
        if let Some(worker) = self.outputs.lock().expect("outputs poisoned").get(id) {
            worker.redraw();
        }
    }

    pub fn stats(&self, id: &str) -> Option<OutputStats> {
        self.outputs.lock().expect("outputs poisoned").get(id).map(OutputWorker::stats)
    }
}

pub fn fit_aspect(size: (u32, u32), aspect: Option<(u32, u32)>) -> [u32; 4] {
    let (width, height) = size;
    let Some((aw, ah)) = aspect.filter(|&(w, h)| w > 0 && h > 0 && width > 0 && height > 0) else {
        return [0, 0, width, height];
    };
    let (fit_w, fit_h) = if width as u64 * ah as u64 > height as u64 * aw as u64 {
        ((height as u64 * aw as u64 / ah as u64) as u32, height)
    } else {
        (width, (width as u64 * ah as u64 / aw as u64) as u32)
    };
    let (fit_w, fit_h) = (fit_w.max(1), fit_h.max(1));
    [(width - fit_w) / 2, (height - fit_h) / 2, fit_w, fit_h]
}

pub(super) fn preview_target(id: &str) -> PreviewTarget {
    PreviewTarget::Output(id.to_string())
}

#[cfg(test)]
mod fit_tests {
    use super::fit_aspect;

    #[test]
    fn letterboxes_and_pillarboxes_to_the_aspect() {
        assert_eq!(fit_aspect((1920, 1080), None), [0, 0, 1920, 1080]);
        assert_eq!(fit_aspect((1920, 1080), Some((4, 3))), [240, 0, 1440, 1080]);
        assert_eq!(fit_aspect((1024, 768), Some((16, 9))), [0, 96, 1024, 576]);
        assert_eq!(fit_aspect((0, 0), Some((16, 9))), [0, 0, 0, 0]);
    }
}
