use serde::{Deserialize, Serialize};

use crate::*;

#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum EngineEvent {
    ServiceChanged {
        service: Option<LiveService>,
        version: u64,
    },

    ProgramChanged {
        program_state: ProgramState,
        version: u64,
    },

    PlaybackChanged {
        playback: Option<PlaybackState>,
        revision: u64,
    },

    ThemesChanged {
        themes: Vec<crate::model::Theme>,
        version: u64,
    },

    MusicChanged {
        music: Option<PlaybackState>,
        revision: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        playlist: Option<PlaylistPlaybackState>,
    },

    Error {
        source: String,
        message: String,
        recoverable: bool,
    },
}

impl EngineSnapshot {
    pub fn sync_events(&self) -> [EngineEvent; 5] {
        [
            EngineEvent::ServiceChanged {
                service: self.service.clone(),
                version: self.version,
            },
            EngineEvent::ProgramChanged {
                program_state: self.program_state.clone(),
                version: self.version,
            },
            EngineEvent::PlaybackChanged {
                playback: self.playback.clone(),
                revision: self.playback_revision,
            },
            EngineEvent::ThemesChanged {
                themes: self.themes.clone(),
                version: self.version,
            },
            EngineEvent::MusicChanged {
                music: self.music.clone(),
                revision: self.music_revision,
                playlist: self.music_playlist.clone(),
            },
        ]
    }
}
