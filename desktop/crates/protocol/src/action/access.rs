use serde::{Deserialize, Serialize};

use crate::{EngineCommand, MusicSource};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Access {
    View,
    Navigate,
    Operate,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    #[default]
    Operator,
    Presenter,
    Viewer,
}

impl Role {
    pub const ALL: [Role; 3] = [Role::Operator, Role::Presenter, Role::Viewer];

    pub fn access(self) -> Access {
        match self {
            Role::Operator => Access::Operate,
            Role::Presenter => Access::Navigate,
            Role::Viewer => Access::View,
        }
    }

    pub fn allows(self, needed: Access) -> bool {
        self.access() >= needed
    }

    pub fn label(self) -> &'static str {
        match self {
            Role::Operator => "operator",
            Role::Presenter => "presenter",
            Role::Viewer => "viewer",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin {
    pub source: String,
    pub role: Role,
    pub local: bool,
}

impl Origin {
    pub fn local(source: impl Into<String>) -> Self {
        Self { source: source.into(), role: Role::Operator, local: true }
    }

    pub fn device(source: impl Into<String>, role: Role) -> Self {
        Self { source: source.into(), role, local: false }
    }

    pub fn allows(&self, needed: Option<Access>) -> bool {
        match needed {
            Some(access) => self.role.allows(access),
            None => self.local,
        }
    }
}

pub fn access_of_command(command: &EngineCommand) -> Option<Access> {
    use EngineCommand::*;
    match command {
        Media { .. } | Play | Pause | Stop | Seek { .. } | Next | Prev | NextItem | PrevItem | Cue { .. } | GoToItem { .. } | NextStep | PrevStep | GoToStep { .. } | StepSubSlide { .. } => Some(Access::Navigate),
        SetAutoplay { .. } | SetStageMessage { .. } | StageTimer { .. } | SetDisplay { .. } | ClearLayer { .. } | ClearAll | ToggleBlack | RestoreClears | SetFrozen { .. } | ShowEmphasis { .. } | HideEmphasis | CloseMusic => Some(Access::Operate),
        PlayMusic { source: MusicSource::Item { .. } } => Some(Access::Operate),
        PlayMusic { source: MusicSource::File { .. } } | SetActiveText { .. } | SetBackground { .. } | LoadService { .. } | SaveService { .. } | StepServiceHistory { .. } | RefreshService | SaveTheme { .. } | DeleteTheme { .. } => None,
    }
}
