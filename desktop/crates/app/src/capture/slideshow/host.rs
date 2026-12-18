use std::path::Path;
use std::sync::Arc;

use office::{Show, State, Step};

pub trait Deck: Send + Sync {
    fn title(&self) -> String;
    fn state(&self) -> State;
    fn send(&self, step: Step);
}

pub trait Host: Send + Sync {
    fn problem(&self) -> Option<String>;
    fn open(&self, path: &Path, size: (u32, u32)) -> Result<Arc<dyn Deck>, String>;
}

pub struct OfficeHost;

impl Deck for Show {
    fn title(&self) -> String {
        Show::title(self).to_string()
    }

    fn state(&self) -> State {
        Show::state(self)
    }

    fn send(&self, step: Step) {
        Show::send(self, step);
    }
}

impl Host for OfficeHost {
    fn problem(&self) -> Option<String> {
        if !cfg!(windows) {
            return Some("Driving PowerPoint works on Windows with PowerPoint installed. Import the slides as pictures instead".into());
        }
        (!office::powerpoint_installed()).then(|| "PowerPoint is not installed on this computer. Install it, or import the slides as pictures instead".into())
    }

    fn open(&self, path: &Path, size: (u32, u32)) -> Result<Arc<dyn Deck>, String> {
        Ok(Arc::new(Show::open(path, size)?))
    }
}
