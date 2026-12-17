use serde::{Deserialize, Serialize};

use crate::*;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Manual,
    Automated,
    External,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BackgroundKind {
    Image,
    Video,
    Shader,
}

pub const SHADER_PREFIX: &str = "shader:";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Background {
    pub kind: BackgroundKind,
    pub path: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum DisplayMode {
    Logo,
    Black,
    Clear,
    #[default]
    Live,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Layer {
    Background,
    Slide,
    Audio,
    Messages,
    Graphics,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default)]
pub struct Cleared {
    pub background: bool,
    pub slide: bool,
    pub audio: bool,
    pub messages: bool,
    pub graphics: bool,
}

impl Cleared {
    pub const ALL: Cleared = Cleared { background: true, slide: true, audio: true, messages: false, graphics: true };

    pub fn get(&self, layer: Layer) -> bool {
        match layer {
            Layer::Background => self.background,
            Layer::Slide => self.slide,
            Layer::Audio => self.audio,
            Layer::Messages => self.messages,
            Layer::Graphics => self.graphics,
        }
    }

    pub fn set(&mut self, layer: Layer, cleared: bool) {
        match layer {
            Layer::Background => self.background = cleared,
            Layer::Slide => self.slide = cleared,
            Layer::Audio => self.audio = cleared,
            Layer::Messages => self.messages = cleared,
            Layer::Graphics => self.graphics = cleared,
        }
    }

    pub fn any(&self) -> bool {
        *self != Cleared::default()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProgramState {
    #[serde(default)]
    pub display: DisplayMode,
    pub mode: Mode,

    pub active_item_id: Option<String>,
    pub next_item_id: Option<String>,

    pub active_step_index: Option<u32>,

    pub active_text: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub active_parallel: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub active_caption: String,

    pub background: Option<Background>,
    #[serde(default)]
    pub stage: StageState,
    #[serde(default)]
    pub cleared: Cleared,
    #[serde(default)]
    pub frozen: bool,
    #[serde(default)]
    pub can_restore: bool,
    #[serde(default)]
    pub motion: MotionState,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layered: Vec<MotionState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub advance_at_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_since_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shown_item_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub starts: Vec<ScheduledStart>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub timers_held: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sequential: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScheduledStart {
    pub item_id: String,
    pub at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct StageState {
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub timer: Option<StageTimer>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct StageTimer {
    pub duration_ms: u64,
    pub remaining_ms: i64,
    pub running_since_ms: Option<i64>,
}

impl StageTimer {
    pub fn remaining_at(&self, now_ms: i64) -> i64 {
        match self.running_since_ms {
            Some(since) => self.remaining_ms - (now_ms - since).max(0),
            None => self.remaining_ms,
        }
    }
}

impl Default for ProgramState {
    fn default() -> Self {
        Self {
            display: DisplayMode::Live,
            mode: Mode::Manual,
            active_item_id: None,
            next_item_id: None,
            active_step_index: None,
            active_text: String::new(),
            active_parallel: String::new(),
            active_caption: String::new(),
            background: None,
            stage: StageState::default(),
            cleared: Cleared::default(),
            frozen: false,
            can_restore: false,
            motion: MotionState::default(),
            layered: Vec::new(),
            advance_at_ms: None,
            active_since_ms: None,
            shown_item_ids: Vec::new(),
            starts: Vec::new(),
            timers_held: false,
            sequential: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct EngineSnapshot {
    #[serde(default)]
    pub themes: Vec<crate::model::Theme>,
    pub program_state: ProgramState,
    pub version: u64,

    pub service: Option<LiveService>,

    #[serde(default)]
    pub playback: Option<PlaybackState>,
    #[serde(default)]
    pub playback_revision: u64,

    #[serde(default)]
    pub music: Option<PlaybackState>,
    #[serde(default)]
    pub music_revision: u64,
}
