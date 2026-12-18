use gear::{GearAction, GearConfig, GearStatus};

use super::GearState;
use crate::settings::write_atomic;

#[tauri::command]
pub fn get_gear_config(state: tauri::State<GearState>) -> Result<GearConfig, String> {
    state.config.lock().map(|c| c.clone()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_gear_config(state: tauri::State<GearState>, config: GearConfig) -> Result<(), String> {
    config.validate()?;
    let mut guard = state.config.lock().map_err(|e| e.to_string())?;
    write_atomic(&state.path, &config).map_err(|e| format!("Saving production gear settings: {e}"))?;
    *guard = config.clone();
    drop(guard);
    state.gear.configure(config);
    Ok(())
}

#[tauri::command]
pub fn get_gear_status(state: tauri::State<GearState>) -> GearStatus {
    state.gear.status()
}

#[tauri::command]
pub fn gear_do(state: tauri::State<GearState>, action: GearAction) {
    state.gear.act(action);
}
