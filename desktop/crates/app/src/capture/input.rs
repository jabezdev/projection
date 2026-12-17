use std::sync::Arc;

use protocol::{CaptureKind, CaptureSource};

use super::{Backend, CaptureStream, FrameSlot};

pub struct Env {
    pub screens: Option<Arc<dyn Backend>>,
}

pub trait Input: Send + Sync {
    fn kind(&self) -> CaptureKind;
    fn label(&self) -> &'static str;
    fn problem(&self) -> Option<String> {
        None
    }
    fn sources(&self) -> anyhow::Result<Vec<CaptureSource>>;
    fn start(&self, source: &CaptureSource, slot: FrameSlot, env: &Env) -> anyhow::Result<Box<dyn CaptureStream>>;
}
