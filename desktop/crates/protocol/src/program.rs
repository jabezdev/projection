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
    LowerThird,
    Overlays,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default)]
pub struct Cleared {
    pub background: bool,
    pub slide: bool,
    pub audio: bool,
    pub messages: bool,
    pub graphics: bool,
    pub lower_third: bool,
    pub overlays: bool,
}

impl Cleared {
    pub const ALL: Cleared = Cleared { background: true, slide: true, audio: true, messages: false, graphics: true, lower_third: true, overlays: true };

    pub fn get(&self, layer: Layer) -> bool {
        match layer {
            Layer::Background => self.background,
            Layer::Slide => self.slide,
            Layer::Audio => self.audio,
            Layer::Messages => self.messages,
            Layer::Graphics => self.graphics,
            Layer::LowerThird => self.lower_third,
            Layer::Overlays => self.overlays,
        }
    }

    pub fn set(&mut self, layer: Layer, cleared: bool) {
        match layer {
            Layer::Background => self.background = cleared,
            Layer::Slide => self.slide = cleared,
            Layer::Audio => self.audio = cleared,
            Layer::Messages => self.messages = cleared,
            Layer::Graphics => self.graphics = cleared,
            Layer::LowerThird => self.lower_third = cleared,
            Layer::Overlays => self.overlays = cleared,
        }
    }

    pub fn any(&self) -> bool {
        *self != Cleared::default()
    }
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProgramState {
    #[serde(default)]
    pub display: DisplayMode,
    pub mode: Mode,

    pub active_item_id: Option<String>,
    pub next_item_id: Option<String>,

    pub active_step_index: Option<u32>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub output_sub_step: u32,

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
    pub audience_message: Option<ActiveAudienceMessage>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub audience_queue: Vec<AudienceMessageRequest>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub active_props: Vec<ActiveProp>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub announcements: Vec<ActiveAnnouncement>,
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
            output_sub_step: 0,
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
            audience_message: None,
            audience_queue: Vec::new(),
            active_props: Vec::new(),
            announcements: Vec::new(),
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
