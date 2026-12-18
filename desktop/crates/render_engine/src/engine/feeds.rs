use super::*;

impl RenderEngine {
    pub fn add_feed(&self, spec: FeedSpec) -> anyhow::Result<()> {
        let (id, role, size) = (spec.id.clone(), spec.role, (spec.width, spec.height));
        let worker = FeedWorker::spawn(self.resources.clone(), spec)?;
        if let Some(scene) = self.scenes.lock().expect("scenes poisoned").get(&id).cloned() {
            worker.set_scene(scene);
        }
        self.roles.lock().expect("roles poisoned").insert(id.clone(), role);
        self.sizes.lock().expect("sizes poisoned").insert(id.clone(), size);
        self.canvases.lock().expect("canvases poisoned").insert(id.clone(), size);
        if let Some(old) = self.feeds.lock().expect("feeds poisoned").insert(id.clone(), worker) {
            old.signal_stop();
            old.join();
        }
        if let Some(previews) = self.previews.lock().expect("previews poisoned").as_ref() {
            previews.set_role(id.clone(), role);
        }
        self.resize_preview(&id);
        Ok(())
    }

    pub fn remove_feed(&self, id: &str) {
        if let Some(worker) = self.feeds.lock().expect("feeds poisoned").remove(id) {
            worker.signal_stop();
            worker.join();
        }
    }

    pub fn has_feed(&self, id: &str) -> bool {
        self.feeds.lock().expect("feeds poisoned").contains_key(id)
    }

    pub fn redraw_feed(&self, id: &str) {
        if let Some(worker) = self.feeds.lock().expect("feeds poisoned").get(id) {
            worker.redraw();
        }
    }
}
