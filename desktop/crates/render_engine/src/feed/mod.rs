use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use crossbeam::channel::Sender;

use crate::output::OutputRole;
use crate::scene::Scene;

mod convert;
mod worker;

pub use convert::{key_matte, to_straight};

#[derive(Clone)]
pub struct FeedFrame {
    pub id: Arc<str>,
    pub width: u32,
    pub height: u32,
    pub pixels: Arc<Vec<u8>>,
    pub transparent: bool,
    pub straight: bool,
    pub repeat: bool,
    pub seq: u64,
}

pub type FrameSink = Arc<dyn Fn(FeedFrame) + Send + Sync>;

pub struct FeedSpec {
    pub id: String,
    pub role: OutputRole,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub backdrop: [u8; 4],
    pub straight_alpha: bool,
    pub sink: FrameSink,
}

#[derive(Default)]
pub(crate) struct Pending {
    pub scene: Mutex<Option<Scene>>,
    pub redraw: AtomicBool,
}

pub(crate) struct FeedWorker {
    pub(crate) events: Sender<()>,
    pub(crate) pending: Arc<Pending>,
    pub(crate) running: Arc<AtomicBool>,
    pub(crate) thread: Option<JoinHandle<()>>,
}
