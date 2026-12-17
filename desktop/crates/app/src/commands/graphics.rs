use std::sync::Arc;

use render_engine::GpuMode;
use serde::Serialize;

use super::DataDir;
use crate::output::NativeOutputs;
use crate::settings::ConfigStore;
use crate::system::gpu_ladder::{label, Ladder, AUTOMATIC};

#[derive(Serialize)]
pub struct GraphicsOption {
    name: &'static str,
    label: &'static str,
}

#[derive(Serialize)]
pub struct Graphics {
    choice: String,
    running: String,
    adapter: Option<String>,
    options: Vec<GraphicsOption>,
}

#[tauri::command]
pub fn get_graphics(config: tauri::State<ConfigStore>, ladder: tauri::State<Arc<Ladder>>, outputs: tauri::State<NativeOutputs>) -> Graphics {
    let mut options = vec![GraphicsOption { name: AUTOMATIC, label: "Automatic (steps down by itself if a start fails)" }];
    options.extend(GpuMode::LADDER.iter().skip(1).map(|mode| GraphicsOption { name: mode.name(), label: label(*mode) }));
    Graphics { choice: config.get().graphics, running: label(ladder.rung()).into(), adapter: outputs.adapter(), options }
}

#[tauri::command]
pub fn set_graphics(config: tauri::State<ConfigStore>, choice: String) -> Result<(), String> {
    if choice != AUTOMATIC && GpuMode::parse(&choice).is_none() {
        return Err(format!("Unknown graphics choice {choice}"));
    }
    config.update(|c| c.graphics = choice).map(drop)
}

#[tauri::command]
pub fn reset_graphics(config: tauri::State<ConfigStore>, data: tauri::State<DataDir>) -> Result<(), String> {
    Ladder::reset(&data.0);
    config.update(|c| c.graphics = AUTOMATIC.into()).map(drop)
}
