mod commands;
mod host;

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use office::Step;
use protocol::{CaptureKind, CaptureSource};

use super::own_window::{self, Running};
use super::{CaptureStream, Env, FrameSlot, Input};
pub use commands::*;
pub use host::{Deck, Host, OfficeHost};

const CHECK: Duration = Duration::from_millis(500);

type Decks = Arc<Mutex<HashMap<String, Arc<dyn Deck>>>>;

pub struct Slideshow {
    host: Arc<dyn Host>,
    decks: Decks,
}

impl Slideshow {
    pub fn new(host: Arc<dyn Host>) -> Self {
        Self { host, decks: Decks::default() }
    }

    pub fn deck(&self, id: &str) -> Option<Arc<dyn Deck>> {
        self.decks.lock().expect("slide shows poisoned").get(id).cloned()
    }
}

pub fn parse_step(text: &str) -> Option<Step> {
    match text {
        "next" => Some(Step::Next),
        "previous" => Some(Step::Previous),
        "first" => Some(Step::First),
        "last" => Some(Step::Last),
        other => other.parse().ok().filter(|n| *n > 0).map(Step::Goto),
    }
}

fn window_title(deck: &dyn Deck, path: &Path) -> String {
    let title = deck.title();
    if title.trim().is_empty() {
        format!("PowerPoint Slide Show - {}", path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
    } else {
        title
    }
}

impl Input for Slideshow {
    fn kind(&self) -> CaptureKind {
        CaptureKind::Slideshow
    }

    fn label(&self) -> &'static str {
        "PowerPoint slide shows"
    }

    fn problem(&self) -> Option<String> {
        self.host.problem()
    }

    fn sources(&self) -> anyhow::Result<Vec<CaptureSource>> {
        Ok(Vec::new())
    }

    fn start(&self, source: &CaptureSource, slot: FrameSlot, env: &Env) -> anyhow::Result<Box<dyn CaptureStream>> {
        let path = std::path::PathBuf::from(&source.id);
        anyhow::ensure!(path.is_file(), "The file {} is not on this computer any more", source.id);
        let size = own_window::size(source.mode.as_deref()).unwrap_or((1920, 1080));
        let (host, decks, id, screens) = (self.host.clone(), self.decks.clone(), source.id.clone(), env.screens.clone());
        let running = Arc::new(AtomicBool::new(true));
        let keep = running.clone();
        std::thread::Builder::new().name("capture-slideshow".into()).spawn(move || {
            let deck = match host.open(&path, size) {
                Ok(deck) => deck,
                Err(e) => return slot.lose(format!("Cannot start the slide show: {e}")),
            };
            decks.lock().expect("slide shows poisoned").insert(id.clone(), deck.clone());
            match own_window::start(&Env { screens }, &window_title(deck.as_ref(), &path), &slot, &keep) {
                Ok(Some(stream)) => {
                    while keep.load(Ordering::Acquire) {
                        std::thread::sleep(CHECK);
                        deck.send(Step::Poll);
                        if deck.state().ended {
                            slot.lose("The slide show was closed in PowerPoint. Cue this item again to start it over".into());
                            break;
                        }
                    }
                    drop(stream);
                }
                Ok(None) => {}
                Err(e) => slot.lose(format!("{e:#}")),
            }
            let mut decks = decks.lock().expect("slide shows poisoned");
            if decks.get(&id).is_some_and(|d| Arc::ptr_eq(d, &deck)) {
                decks.remove(&id);
            }
        })?;
        Ok(Box::new(Running(running)))
    }
}

#[cfg(test)]
mod tests;
