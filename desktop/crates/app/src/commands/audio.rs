use std::sync::Arc;

use protocol::{AudioBus, AudioDeviceInfo, AudioLevels, AudioRouting, AudioRoutingStatus};
use serde::Serialize;

use crate::output::media::NativeMedia;
use crate::settings::ConfigStore;

#[derive(Debug, Clone, Serialize)]
pub struct AudioDevices {
    pub outputs: Vec<AudioDeviceInfo>,
    pub inputs: Vec<AudioDeviceInfo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AudioRoutingState {
    pub routing: AudioRouting,
    pub status: AudioRoutingStatus,
}

fn map_device(info: media_engine::AudioDeviceInfo) -> AudioDeviceInfo {
    AudioDeviceInfo {
        name: info.name,
        channels: info.channels,
        rate: info.rate,
        is_default: info.is_default,
    }
}

#[tauri::command]
pub async fn get_audio_devices() -> Result<AudioDevices, String> {
    tauri::async_runtime::spawn_blocking(|| AudioDevices {
        outputs: media_engine::list_output_devices().into_iter().map(map_device).collect(),
        inputs: media_engine::list_input_devices().into_iter().map(map_device).collect(),
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_audio_routing(config: tauri::State<ConfigStore>, media: tauri::State<Arc<NativeMedia>>) -> AudioRoutingState {
    AudioRoutingState {
        routing: config.get().audio_routing,
        status: media.routing_status(),
    }
}

#[tauri::command]
pub fn set_audio_routing(
    config: tauri::State<ConfigStore>,
    media: tauri::State<Arc<NativeMedia>>,
    routing: AudioRouting,
) -> Result<AudioRoutingStatus, String> {
    media.set_routing(&routing);
    config.update(|c| c.audio_routing = routing)?;
    Ok(media.routing_status())
}

#[tauri::command]
pub fn test_audio_bus(media: tauri::State<Arc<NativeMedia>>, bus: AudioBus) -> Result<(), String> {
    media.play_test_chime(bus).map_err(|e| format!("Could not play test chime: {e}"))
}

#[tauri::command]
pub fn get_audio_levels(media: tauri::State<Arc<NativeMedia>>) -> AudioLevels {
    media.take_levels()
}
