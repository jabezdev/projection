
use serde::{Deserialize, Serialize};

use crate::model::{Service, Theme};
use crate::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum EngineCommand {
    Media {
        #[serde(default)]
        session_id: Option<SessionId>,
        action: MediaAction,
    },

    Play,
    Pause,
    Stop,

    Next,
    Prev,

    NextItem,
    PrevItem,
    Cue { item_id: String, index: u32 },
    GoToItem {
        item_id: String,
    },
    NextStep,
    PrevStep,
    GoToStep {
        index: u32,
    },
    StepSubSlide {
        delta: i32,
    },

    Seek {
        time_ms: i64,
    },

    SetActiveText {
        text: String,
    },
    SetAutoplay { enabled: bool },
    SetStageMessage { text: String },
    StageTimer { action: TimerAction },
    SetDisplay {
        display: DisplayMode,
    },
    ClearLayer { layer: Layer },
    ClearAll,
    ToggleBlack,
    RestoreClears,
    SetFrozen { frozen: bool },

    SetBackground {
        path: String,
    },

    LoadService {
        service_id: String,
    },
    SaveService {
        service: Service,
    },
    StepServiceHistory {
        service_id: String,
        redo: bool,
        #[serde(default)]
        request: u64,
    },
    RefreshService,

    SaveTheme { theme: Theme },
    DeleteTheme { theme_id: String },

    ShowEmphasis { item_id: String, cue_id: String },
    HideEmphasis,

    PlayMusic { source: MusicSource },
    CloseMusic,

    ShowAudienceMessage {
        message: AudienceMessageRequest,
        #[serde(default)]
        immediate: bool,
    },
    DismissAudienceMessage,
    RemoveQueuedMessage {
        id: String,
    },
    ClearAudienceQueue,

    SetPropActive {
        prop_id: String,
        active: bool,
        #[serde(default)]
        locked: bool,
        #[serde(default)]
        auto_clear_ms: Option<u64>,
    },
    ClearProps {
        #[serde(default)]
        include_locked: bool,
    },

    StartAnnouncement {
        loop_id: String,
        slide_count: usize,
        interval_ms: u64,
        #[serde(default)]
        slide_durations_ms: Vec<u64>,
        #[serde(default)]
        shuffle: bool,
        #[serde(default)]
        stop_on_cue: bool,
        #[serde(default)]
        targets: OverlayTargets,
    },
    AnnouncementAction {
        loop_id: String,
        action: AnnouncementControl,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MusicSource {
    Item { item_id: String },
    File { path: String },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TimerAction {
    Start { duration_ms: u64 },
    Pause,
    Resume,
    Adjust { delta_ms: i64 },
    Clear,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CommandDomain {
    Editor,
    Live,
}

impl EngineCommand {
    pub fn normalize(self) -> Self {
        let action = match self {
            EngineCommand::Play => MediaAction::Play,
            EngineCommand::Pause => MediaAction::Pause,
            EngineCommand::Stop => MediaAction::Stop,
            EngineCommand::Seek { time_ms } => MediaAction::Seek { position_ms: time_ms.max(0) as u64 },
            other => return other,
        };
        EngineCommand::Media { session_id: None, action }
    }

    pub fn domain(&self) -> CommandDomain {
        match self {
            EngineCommand::LoadService { .. } | EngineCommand::SaveService { .. } | EngineCommand::SaveTheme { .. } | EngineCommand::DeleteTheme { .. } | EngineCommand::StepServiceHistory { .. } | EngineCommand::RefreshService => {
                CommandDomain::Editor
            }

            _ => CommandDomain::Live,
        }
    }
}
