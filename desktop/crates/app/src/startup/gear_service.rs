use std::path::Path;
use std::sync::Mutex;

use gear::{Gear, GearConfig, Observed};
use tauri::Manager;
use tokio::sync::broadcast::error::RecvError;

use super::{Channels, NoticeAction, StartupNotice};
use crate::gear::{GearState, FILENAME};
use crate::now_ms;
use crate::settings::load_or_set_aside;
use core_engine::EngineEvent;

pub(super) fn load(app: &tauri::App, dir: &Path) -> Option<StartupNotice> {
    let path = dir.join(FILENAME);
    let loaded = load_or_set_aside::<GearConfig>(&path, now_ms());
    let (gear, actor) = Gear::channel();
    tauri::async_runtime::spawn(actor.run());
    gear.configure(loaded.value.clone());
    app.manage(GearState { gear, config: Mutex::new(loaded.value), path });
    loaded.set_aside.map(|aside| {
        StartupNotice::new(
            "Your production gear settings were reset",
            format!("The saved file could not be read, so OBS, projector, ATEM and lighting control started switched off. The unreadable file was kept as {}.", aside.display()),
            "Open Settings, Gear, and enter your devices again if you use them.",
        )
        .with(NoticeAction::Gear)
    })
}

pub(super) fn follow(app: &tauri::App, channels: &Channels) {
    let handle = app.handle().clone();
    let snapshot = channels.snapshot.clone();
    let mut events = channels.events.subscribe();
    tauri::async_runtime::spawn(async move {
        let mut last: Option<Observed> = None;
        loop {
            match events.recv().await {
                Ok(EngineEvent::ProgramChanged { .. } | EngineEvent::ServiceChanged { .. }) | Err(RecvError::Lagged(_)) => {}
                Ok(_) => continue,
                Err(RecvError::Closed) => break,
            }
            let observed = Observed::of(&snapshot.read().expect("snapshot lock poisoned"));
            if last.as_ref() != Some(&observed) {
                handle.state::<GearState>().gear.observed(observed.clone());
                last = Some(observed);
            }
        }
    });
}
