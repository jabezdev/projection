use std::time::Duration;

use network_server::discover::{self, Found};
use room::guests::MAX_GUESTS;
use room::{random_id, Following, Guest};

use super::view::{settings, RoomSettings};
use super::RoomState;
use crate::settings::ConfigStore;

#[tauri::command]
pub fn get_room_settings(state: tauri::State<RoomState>, config: tauri::State<ConfigStore>) -> RoomSettings {
    let follow = state.follow.lock().map(|s| s.clone()).unwrap_or_default();
    settings(&state.room, &config, follow)
}

#[tauri::command]
pub fn room_set_congregation(state: tauri::State<RoomState>, enabled: bool) -> Result<(), String> {
    state.room.configure(|s| s.congregation = enabled)
}

#[tauri::command]
pub fn room_renew_key(state: tauri::State<RoomState>) -> Result<(), String> {
    state.room.configure(|s| s.key = random_id::<6>())
}

#[tauri::command]
pub fn room_guest_create(state: tauri::State<RoomState>, label: String, hours: u32, max_files: u32) -> Result<(), String> {
    let now = crate::now_ms();
    state.room.configure(|s| {
        s.guests.retain(|g| g.expires_ms > now);
        if s.guests.len() >= MAX_GUESTS {
            return Err(format!("There are already {MAX_GUESTS} guest links. Remove one first."));
        }
        s.guests.push(Guest::new(random_id::<4>(), random_id::<12>(), &label, hours, max_files, now));
        Ok(())
    })?
}

#[tauri::command]
pub fn room_guest_revoke(state: tauri::State<RoomState>, id: String) -> Result<(), String> {
    state.room.configure(|s| s.guests.retain(|g| g.id != id))
}

#[tauri::command]
pub async fn room_discover(config: tauri::State<'_, ConfigStore>) -> Result<Vec<Found>, String> {
    let port = config.get().ws_port;
    tauri::async_runtime::spawn_blocking(move || discover::others(port, Duration::from_millis(1500))).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn room_follow_pair(state: tauri::State<'_, RoomState>, address: String, code: String) -> Result<(), String> {
    let address = room::follow::address_of(&address)?;
    let token = room::follow::pair(&address, &code, &crate::remote::identity().name).await?;
    let name = room::follow::ping(&address, &token).await?;
    state.room.configure(|s| s.following = Some(Following { address, token, name, enabled: true }))
}

#[tauri::command]
pub fn room_follow_set(state: tauri::State<RoomState>, enabled: bool) -> Result<(), String> {
    state.room.configure(|s| match s.following.as_mut() {
        Some(following) => {
            following.enabled = enabled;
            Ok(())
        }
        None => Err("Pair with another computer first".to_string()),
    })?
}

#[tauri::command]
pub fn room_follow_forget(state: tauri::State<RoomState>) -> Result<(), String> {
    state.room.configure(|s| s.following = None)
}
