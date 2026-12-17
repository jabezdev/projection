use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Arc, RwLock};

use tauri::{Emitter, Manager};

use super::quit_guard::QuitGuard;
use crate::output::displays::OutputRoutes;

use super::Channels;
use crate::settings::{save_config, AppConfig};
use crate::shutdown_native;

pub(super) fn exit_app_on_close(app: &tauri::App, channels: &Channels, config: Arc<RwLock<AppConfig>>, config_path: PathBuf) {
    let Some(window) = app.get_webview_window("main") else {
        log::error!("The operator window is missing");
        return;
    };
    let shutting_down = channels.shutting_down.clone();
    let shutdown_tx = channels.shutdown_tx.clone();
    let handle = app.handle().clone();
    app.manage(QuitGuard::default());
    window.on_window_event(move |event| {
        if let tauri::WindowEvent::CloseRequested { api, .. } = event {
            let on_air = handle.try_state::<OutputRoutes>().is_some_and(|routes| routes.any_shown());
            if handle.state::<QuitGuard>().should_ask(on_air) {
                api.prevent_close();
                let _ = handle.emit_to("main", "app:quit-requested", ());
                return;
            }
            shutting_down.store(true, Ordering::Release);
            let _ = shutdown_tx.send(true);
            if let Ok(config) = config.read() {
                save_config(&config_path, &config);
            }
            shutdown_native(&handle);
            handle.exit(0);
        }
    });
}
