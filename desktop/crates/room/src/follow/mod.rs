mod plan;
mod session;
mod wire;

use std::sync::{Arc, Mutex};

use protocol::{Action, EngineCommand};
use serde::Serialize;

pub use plan::{plan, Step};
pub use session::run;
pub use wire::{address_of, pair, ping};

pub trait Local: Send + Sync + 'static {
    fn act(&self, action: Action) -> Result<bool, String>;
    fn command(&self, command: EngineCommand) -> Result<(), String>;
    fn service_id(&self) -> Option<String>;
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    #[default]
    Off,
    Connecting,
    Following,
    Waiting,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Status {
    pub state: State,
    pub message: Option<String>,
}

pub type Shared = Arc<Mutex<Status>>;
