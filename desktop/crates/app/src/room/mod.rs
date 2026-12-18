mod commands;
mod local;
mod notify;
mod settings;
mod view;

use std::sync::Arc;

use network_server::pairing::Pairing;
use room::Room;
use tokio::sync::watch;

use crate::actions::Dispatcher;

pub use commands::*;
pub use settings::*;

pub struct RoomState {
    pub room: Arc<Room>,
    pub pairing: Arc<Pairing>,
    pub follow: room::follow::Shared,
    pub actions: Dispatcher,
}

pub fn start(app: &tauri::App, room: Arc<Room>, pairing: Arc<Pairing>, actions: Dispatcher, shutdown: watch::Receiver<bool>) {
    use tauri::Manager;
    let follow: room::follow::Shared = Arc::default();
    notify::start(app.handle().clone(), room.clone(), shutdown.clone());
    tauri::async_runtime::spawn(room::follow::run(room.clone(), Arc::new(local::Followed(actions.clone())), follow.clone(), shutdown));
    app.manage(RoomState { room, pairing, follow, actions });
}
