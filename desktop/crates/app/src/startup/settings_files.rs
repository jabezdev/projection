use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};

use core_engine::EngineCommand;
use media_engine::hwaccel::{self, DecoderChoice};
use tauri::Manager;

use super::{NoticeAction, StartupNotice};
use crate::output::displays::OutputRoutes;
use crate::engine_host::EngineHandle;
use crate::input::InputState;
use crate::now_ms;
use crate::settings::{load_config, load_or_set_aside, AppConfig, ConfigStore, OutputState, CONFIG_FILENAME};

pub(super) fn load_output_and_input_settings(app: &tauri::App, dir: &Path) -> Vec<StartupNotice> {
    let output_path = dir.join("output-settings.json");
    let output_config = load_or_set_aside(&output_path, now_ms());
    let routes_path = dir.join("output-displays.json");
    let saved_routes = load_or_set_aside(&routes_path, now_ms());
    let (outputs_store, outputs_aside) = crate::output::outputs_store::OutputsStore::load(dir, now_ms());
    let (overlays_store, overlays_aside) = crate::output::overlays_store::OverlaysStore::load(dir, now_ms());
    let (input_state, input_aside) = InputState::load(dir, now_ms());

    let warnings = [
        output_config.set_aside.as_ref().map(|aside| reset_notice("projection and confidence settings", aside, "Check the look in Settings, Projection and Confidence, before the service.").with(NoticeAction::Projection)),
        saved_routes.set_aside.as_ref().map(|aside| reset_notice("screen assignments", aside, "Choose the display for each screen again with the settings button next to each screen in the Outputs column.")),
        outputs_aside.as_ref().map(|aside| reset_notice("output definitions", aside, "Review your configured outputs in Settings, Outputs.").with(NoticeAction::Projection)),
        overlays_aside.as_ref().map(|aside| reset_notice("overlays and messages", aside, "Review your saved templates, props and announcement loops in Overlays.")),
        input_aside.as_ref().map(|aside| reset_notice("controls and shortcuts", aside, "Check your keyboard, MIDI and Stream Deck bindings in Settings, Controls.").with(NoticeAction::Controls)),
    ]
    .into_iter()
    .flatten()
    .collect();

    app.manage(input_state);
    app.manage(OutputState { config: Mutex::new(output_config.value), path: output_path });
    app.manage(outputs_store);
    app.manage(overlays_store);
    app.manage(OutputRoutes::new(saved_routes.value, routes_path));
    warnings
}

fn reset_notice(what: &str, aside: &Path, next: &str) -> StartupNotice {
    StartupNotice::new(
        format!("Your {what} were reset"),
        format!("The saved file could not be read, so PALTO started with the default {what}. The unreadable file was kept as {}.", aside.display()),
        next,
    )
}

pub(super) fn load_app_config(app: &tauri::App, dir: &Path, engine: &EngineHandle) -> (Arc<RwLock<AppConfig>>, PathBuf) {
    let path = dir.join(CONFIG_FILENAME);
    let config = load_config(&path);
    hwaccel::set_choice(DecoderChoice::parse(&config.video_decoder));
    if let Err(e) = engine.command(EngineCommand::SetAutoplay { enabled: config.media_autoplay }) {
        log::warn!("Applying media autoplay: {e}");
    }
    let config = Arc::new(RwLock::new(config));
    app.manage(ConfigStore { value: config.clone(), path: path.clone() });
    (config, path)
}
