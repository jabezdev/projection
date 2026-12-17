use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use protocol::{CaptureKind, CaptureSource};
use render_engine::PixelFrame;
use serde::Serialize;

use super::*;

pub(super) const LINGER: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CaptureStatus {
    pub id: String,
    pub name: String,
    pub error: Option<String>,
}

pub(super) struct Entry {
    pub(super) source: CaptureSource,
    pub(super) _stream: Box<dyn CaptureStream>,
    pub(super) slot: FrameSlot,
}

type Lingering = Arc<Mutex<HashMap<String, (Entry, Instant)>>>;

pub struct Captures {
    pub(super) backends: Vec<Arc<dyn Backend>>,
    pub(super) inputs: Vec<Arc<dyn Input>>,
    pub(super) choice: Mutex<String>,
    pub(super) running: Mutex<HashMap<String, Entry>>,
    pub(super) failed: Mutex<HashMap<String, (CaptureSource, String, FrameSlot)>>,
    lingering: Lingering,
}

impl Captures {
    pub fn new(choice: &str, data_dir: &std::path::Path, inputs: Vec<Arc<dyn Input>>) -> Self {
        Self::with_backends(detect(Some(data_dir)), inputs, choice)
    }

    pub(super) fn with_backends(backends: Vec<Arc<dyn Backend>>, inputs: Vec<Arc<dyn Input>>, choice: &str) -> Self {
        Self { backends, inputs, choice: Mutex::new(choice.to_string()), running: Mutex::default(), failed: Mutex::default(), lingering: Lingering::default() }
    }

    pub fn method_labels(&self) -> Vec<&'static str> {
        self.backends.iter().map(|b| b.label()).collect()
    }

    pub fn backend(&self) -> Option<Arc<dyn Backend>> {
        let choice = self.choice.lock().expect("capture choice poisoned").clone();
        self.backends.iter().find(|b| b.name() == choice).or(self.backends.first()).cloned()
    }

    pub fn input(&self, kind: CaptureKind) -> Option<Arc<dyn Input>> {
        self.inputs.iter().find(|i| i.kind() == kind).cloned()
    }

    pub fn set_choice(&self, choice: &str) {
        *self.choice.lock().expect("capture choice poisoned") = choice.to_string();
        let sources: Vec<CaptureSource> = self.running.lock().expect("captures poisoned").values().filter(|e| e.source.kind.is_screen_or_window()).map(|e| e.source.clone()).collect();
        self.running.lock().expect("captures poisoned").retain(|_, e| !e.source.kind.is_screen_or_window());
        self.failed.lock().expect("captures poisoned").retain(|_, (s, ..)| !s.kind.is_screen_or_window());
        self.lingering.lock().expect("captures poisoned").clear();
        self.set_active(&sources);
    }

    fn start(&self, source: &CaptureSource, slot: FrameSlot) -> anyhow::Result<Box<dyn CaptureStream>> {
        if source.kind.is_screen_or_window() {
            return match self.backend() {
                Some(backend) => backend.start(source, slot),
                None => Err(anyhow::anyhow!("No screen capture method is available on this computer")),
            };
        }
        match self.input(source.kind) {
            Some(input) => match input.problem() {
                Some(problem) => Err(anyhow::anyhow!(problem)),
                None => input.start(source, slot, &Env { screens: self.backend() }),
            },
            None => Err(anyhow::anyhow!("This kind of source is not available on this computer")),
        }
    }

    pub fn set_active(&self, sources: &[CaptureSource]) {
        let mut running = self.running.lock().expect("captures poisoned");
        let mut failed = self.failed.lock().expect("captures poisoned");
        let mut lingering = self.lingering.lock().expect("captures poisoned");
        let now = Instant::now();
        let stale: Vec<String> = running.iter().filter(|(id, e)| !sources.iter().any(|s| s.id == **id && *s == e.source)).map(|(id, _)| id.clone()).collect();
        for id in stale {
            if let Some(entry) = running.remove(&id) {
                lingering.insert(id, (entry, now));
            }
        }
        lingering.retain(|_, (_, at)| now.duration_since(*at) < LINGER);
        failed.retain(|id, (s, ..)| sources.iter().any(|a| a.id == *id && a == s));
        let evicted = !lingering.is_empty();
        for source in sources {
            if running.contains_key(&source.id) || failed.contains_key(&source.id) {
                continue;
            }
            if let Some((entry, _)) = lingering.remove(&source.id).filter(|(e, _)| e.source == *source && e.slot.lost().is_none()) {
                running.insert(source.id.clone(), entry);
                continue;
            }
            let slot = FrameSlot::default();
            match self.start(source, slot.clone()) {
                Ok(stream) => {
                    log::info!("Capturing {} ({})", source.name, source.id);
                    running.insert(source.id.clone(), Entry { source: source.clone(), _stream: stream, slot });
                }
                Err(e) => {
                    log::error!("Cannot capture {}: {e:#}", source.name);
                    let reason = format!("{e:#}");
                    slot.lose(reason.clone());
                    failed.insert(source.id.clone(), (source.clone(), reason, slot));
                }
            }
        }
        drop((running, failed));
        if evicted {
            let lingering = self.lingering.clone();
            let _ = std::thread::Builder::new().name("capture-linger".into()).spawn(move || {
                std::thread::sleep(LINGER + Duration::from_millis(100));
                let now = Instant::now();
                lingering.lock().expect("captures poisoned").retain(|_, (_, at)| now.duration_since(*at) < LINGER);
            });
        }
    }

    pub fn frame(&self, id: &str) -> Option<Arc<dyn PixelFrame>> {
        let slot = self.running.lock().expect("captures poisoned").get(id).map(|e| e.slot.clone());
        let slot = slot.or_else(|| self.failed.lock().expect("captures poisoned").get(id).map(|(.., slot)| slot.clone()));
        match slot {
            Some(slot) => slot.frame(Instant::now()).map(|f| f as Arc<dyn PixelFrame>),
            None => None,
        }
    }

    pub fn status(&self) -> Vec<CaptureStatus> {
        let running = self.running.lock().expect("captures poisoned");
        let failed = self.failed.lock().expect("captures poisoned");
        running
            .values()
            .map(|e| CaptureStatus { id: e.source.id.clone(), name: e.source.name.clone(), error: e.slot.lost() })
            .chain(failed.values().map(|(source, error, _)| CaptureStatus { id: source.id.clone(), name: source.name.clone(), error: Some(error.clone()) }))
            .collect()
    }

    pub fn shutdown(&self) {
        self.running.lock().expect("captures poisoned").clear();
        self.lingering.lock().expect("captures poisoned").clear();
    }
}
