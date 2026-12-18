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
