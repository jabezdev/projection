mod host;
mod url;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use protocol::{CaptureKind, CaptureSource};

use super::own_window::{self, Running, POLL};
use super::{CaptureStream, Env, FrameSlot, Input};
pub use host::{Host, Page, TauriHost};
pub use url::{parse, PageKind};

pub fn size_of(mode: Option<&str>) -> (u32, u32) {
    own_window::size(mode).unwrap_or((1280, 720))
}

type Pages = Arc<Mutex<HashMap<String, Arc<dyn Page>>>>;

pub struct Web {
    host: Arc<dyn Host>,
    pages: Pages,
    next: AtomicU32,
}

impl Web {
    pub fn new(host: Arc<dyn Host>) -> Self {
        Self { host, pages: Pages::default(), next: AtomicU32::new(1) }
    }

    pub fn page(&self, id: &str) -> Option<Arc<dyn Page>> {
        self.pages.lock().expect("web pages poisoned").get(id).cloned()
    }
}

impl Input for Web {
    fn kind(&self) -> CaptureKind {
        CaptureKind::Web
    }

    fn label(&self) -> &'static str {
        "Web pages, YouTube, Google Slides and Canva"
    }

    fn sources(&self) -> anyhow::Result<Vec<CaptureSource>> {
        Ok(Vec::new())
    }

    fn start(&self, source: &CaptureSource, slot: FrameSlot, env: &Env) -> anyhow::Result<Box<dyn CaptureStream>> {
        let target = parse(&source.id).map_err(|e| anyhow::anyhow!(e))?;
        let title = format!("PALTO web source {}", self.next.fetch_add(1, Ordering::Relaxed));
        let size = size_of(source.mode.as_deref());
        let (host, pages, id, screens) = (self.host.clone(), self.pages.clone(), source.id.clone(), env.screens.clone());
        let running = Arc::new(AtomicBool::new(true));
        let keep = running.clone();
        std::thread::Builder::new().name("capture-web".into()).spawn(move || {
            let page = match host.open(&title, &target.url, size) {
                Ok(page) => page,
                Err(e) => return slot.lose(format!("Cannot open the page: {e:#}")),
            };
            pages.lock().expect("web pages poisoned").insert(id.clone(), page.clone());
            match own_window::start(&Env { screens }, &title, &slot, &keep) {
                Ok(Some(stream)) => {
                    while keep.load(Ordering::Acquire) {
                        std::thread::sleep(POLL);
                    }
                    drop(stream);
                }
                Ok(None) => {}
                Err(e) => slot.lose(format!("{e:#}")),
            }
            let mut pages = pages.lock().expect("web pages poisoned");
            if pages.get(&id).is_some_and(|p| Arc::ptr_eq(p, &page)) {
                pages.remove(&id);
            }
        })?;
        Ok(Box::new(Running(running)))
    }
}

#[cfg(test)]
mod tests;
