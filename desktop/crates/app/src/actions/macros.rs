use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use protocol::{Macro, MacroFile, MacroStep, Origin};

use super::Dispatcher;
use crate::settings::{load_or_set_aside, write_atomic};

pub const FILENAME: &str = "macros.json";
const MAX_RUNNING: usize = 4;
const SLICE: Duration = Duration::from_millis(50);

pub struct Macros {
    file: Mutex<MacroFile>,
    path: PathBuf,
    generation: AtomicU64,
    running: AtomicUsize,
}

struct Running<'a>(&'a AtomicUsize);

impl Drop for Running<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

impl Macros {
    pub fn load(dir: &std::path::Path, now_ms: i64) -> (Self, Option<PathBuf>) {
        let path = dir.join(FILENAME);
        let loaded = load_or_set_aside::<MacroFile>(&path, now_ms);
        let file = if loaded.value.validate().is_ok() { loaded.value } else { MacroFile::default() };
        (Self { file: Mutex::new(file), path, generation: AtomicU64::new(0), running: AtomicUsize::new(0) }, loaded.set_aside)
    }

    pub fn list(&self) -> Vec<Macro> {
        self.file.lock().map(|f| f.macros.clone()).unwrap_or_default()
    }

    pub fn save(&self, mut macros: Vec<Macro>) -> Result<Vec<Macro>, String> {
        for item in &mut macros {
            if item.id.is_empty() {
                item.id = uuid::Uuid::new_v4().to_string();
            }
            item.name = item.name.trim().to_string();
        }
        let file = MacroFile { macros };
        file.validate()?;
        write_atomic(&self.path, &file).map_err(|e| format!("Saving macros: {e}"))?;
        *self.file.lock().map_err(|e| e.to_string())? = file.clone();
        Ok(file.macros)
    }

    pub fn stop(&self) {
        self.generation.fetch_add(1, Ordering::AcqRel);
    }

    pub fn run(&self, dispatcher: &Dispatcher, id: &str) -> Result<(), String> {
        let item = self.list().into_iter().find(|m| m.id == id).ok_or("That macro no longer exists")?;
        if self.running.fetch_add(1, Ordering::AcqRel) >= MAX_RUNNING {
            self.running.fetch_sub(1, Ordering::AcqRel);
            return Err("Four macros are already running. Stop them first.".into());
        }
        let generation = self.generation.load(Ordering::Acquire);
        let dispatcher = dispatcher.clone();
        let spawned = std::thread::Builder::new().name("macro".into()).spawn(move || {
            let macros = dispatcher.macros();
            let _running = Running(&macros.running);
            macros.play(&dispatcher, &item, generation);
        });
        spawned.map(|_| ()).map_err(|e| {
            self.running.fetch_sub(1, Ordering::AcqRel);
            format!("Starting the macro: {e}")
        })
    }

    pub fn run_on_start(&self, dispatcher: &Dispatcher) {
        for item in self.list().into_iter().filter(|m| m.on_start) {
            if let Err(e) = self.run(dispatcher, &item.id) {
                log::warn!("Starting macro {}: {e}", item.name);
            }
        }
    }

    fn play(&self, dispatcher: &Dispatcher, item: &Macro, generation: u64) {
        let origin = Origin::local(format!("macro {}", item.name));
        for step in &item.steps {
            if self.generation.load(Ordering::Acquire) != generation {
                return;
            }
            match step {
                MacroStep::Do { action } => {
                    if dispatcher.act(action.clone(), &origin).is_err() {
                        return;
                    }
                }
                MacroStep::Wait { ms } => {
                    let mut left = Duration::from_millis(u64::from(*ms));
                    while !left.is_zero() {
                        if self.generation.load(Ordering::Acquire) != generation {
                            return;
                        }
                        let slice = left.min(SLICE);
                        std::thread::sleep(slice);
                        left -= slice;
                    }
                }
            }
        }
    }
}
