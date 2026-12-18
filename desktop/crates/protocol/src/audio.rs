use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AudioBus {
    Video,
    Music,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum ChannelRoute {
    Stereo {
        #[serde(default)]
        first: u16,
    },
    Mono {
        #[serde(default)]
        channel: u16,
    },
    MonoSum,
}

impl Default for ChannelRoute {
    fn default() -> Self {
        Self::Stereo { first: 0 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default)]
pub struct BusRoute {
    pub device: Option<String>,
    pub channels: ChannelRoute,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default)]
pub struct AudioRouting {
    pub video: BusRoute,
    pub music: BusRoute,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AudioDeviceInfo {
    pub name: String,
    pub channels: u16,
    pub rate: u32,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct BusStatus {
    pub active_device: Option<String>,
    pub channels: u16,
    pub rate: u32,
    pub fallback: bool,
    pub unavailable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct AudioRoutingStatus {
    pub video: BusStatus,
    pub music: BusStatus,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Default)]
pub struct AudioLevels {
    pub video: f32,
    pub music: f32,
    pub master: f32,
}

pub const MAX_CROSSFADE_MS: u32 = 10_000;
pub const DEFAULT_CROSSFADE_MS: u32 = 3_000;

fn default_true() -> bool {
    true
}

fn default_crossfade_ms() -> u32 {
    DEFAULT_CROSSFADE_MS
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AudioPlaylistTrack {
    pub id: String,
    pub title: String,
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AudioPlaylist {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub tracks: Vec<AudioPlaylistTrack>,
    #[serde(default = "default_true")]
    pub looping: bool,
    #[serde(default)]
    pub shuffle: bool,
    #[serde(default = "default_crossfade_ms")]
    pub crossfade_ms: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlaylistPlaybackState {
    pub playlist_id: String,
    pub name: String,
    pub tracks: Vec<AudioPlaylistTrack>,
    pub order: Vec<usize>,
    pub current_index: usize,
    pub looping: bool,
    pub shuffle: bool,
    pub crossfade_ms: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RecordingSource {
    Input {
        #[serde(default)]
        device: Option<String>,
    },
    Program,
}

impl Default for RecordingSource {
    fn default() -> Self {
        Self::Input { device: None }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecordingMarker {
    pub at_ms: u64,
    pub label: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct RecordingConfig {
    pub source: RecordingSource,
    pub folder: Option<String>,
    #[serde(default = "default_true")]
    pub auto_markers: bool,
}

impl Default for RecordingConfig {
    fn default() -> Self {
        Self {
            source: RecordingSource::default(),
            folder: None,
            auto_markers: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct RecordingStatus {
    pub active: bool,
    pub paused: bool,
    pub elapsed_ms: u64,
    pub bytes_written: u64,
    pub level: f32,
    pub file_path: Option<String>,
    pub source_label: String,
    pub markers: Vec<RecordingMarker>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecordingEntry {
    pub file_name: String,
    pub path: String,
    pub bytes: u64,
    pub duration_ms: u64,
    pub modified_ms: i64,
    pub markers: Vec<RecordingMarker>,
}
