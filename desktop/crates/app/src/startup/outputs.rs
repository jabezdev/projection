use std::path::Path;
use std::sync::{Arc, RwLock};

use tauri::{Emitter, Manager, Window};
use tokio::sync::broadcast::error::RecvError;

use super::Channels;
use crate::capture::Captures;
use crate::library::fit::Fitter;
use crate::output::displays::hotplug::HotplugWatcher;
use crate::output::displays::{show_outputs_if_requested, WINDOWED_SIZE};
use crate::output::feeds::{notify, scene_text, Feeds};
use crate::output::media::NativeMedia;
use crate::output::outputs_store::{role_for_kind, OutputsStore};
use crate::output::scene::SceneFeed;
use crate::output::NativeOutputs;
use crate::settings::{AppConfig, OutputState};

pub(super) fn start(app: &tauri::App, channels: &Channels, config: &Arc<RwLock<AppConfig>>, dir: &Path, fitter: Arc<Fitter>) -> anyhow::Result<Arc<NativeMedia>> {
    let projection_size = config.read().expect("config lock poisoned").projection_size.unwrap_or(WINDOWED_SIZE);
    let defs = app.state::<OutputsStore>().snapshot().outputs;
    let mut windows = Vec::with_capacity(defs.len());
    let mut projection_window = None;
    for def in defs.into_iter().filter(|def| !def.is_windowless()) {
        let initial_size = if def.id == protocol::MAIN_AUDIENCE { projection_size } else { WINDOWED_SIZE };
        let window = crate::output::build_output_window(app, &def.id, &def.window_title(), initial_size)?;
        let _ = window.set_cursor_visible(!def.hide_cursor);
        if def.id == protocol::MAIN_AUDIENCE {
            projection_window = Some(window.clone());
        }
        windows.push((window, def.id, role_for_kind(def.kind)));
    }

    let media = NativeMedia::start(channels.engine.clone())?;
    media.set_master(config.read().expect("config lock poisoned").master_volume);
    app.manage(media.clone());
    let captures = Arc::new(Captures::new(&config.read().expect("config lock poisoned").capture_method, dir));
    app.manage(captures.clone());
    crate::output::start(app, &windows, media.frames(captures.clone()))?;

    let feed = start_scene_feed(app, channels, &media, captures, fitter)?;
    app.manage(feed);
    crate::output::feeds::start_all(app.handle(), &app.state::<OutputsStore>().snapshot());
    app.manage(HotplugWatcher::start(app.handle().clone()));
    show_outputs_if_requested(app.handle());
    if let Some(projection) = projection_window {
        remember_projection_size(&projection, config.clone());
    }
    Ok(media)
}

fn start_scene_feed(app: &tauri::App, channels: &Channels, media: &Arc<NativeMedia>, captures: Arc<Captures>, fitter: Arc<Fitter>) -> anyhow::Result<SceneFeed> {
    let style_source = app.handle().clone();
    let outputs_source = app.handle().clone();
    let size_source = app.handle().clone();
    let outputs = app.handle().clone();
    let media = media.clone();
    let feed = SceneFeed::start(
        channels.snapshot.clone(),
        move || style_source.state::<OutputState>().config.lock().map(|c| c.clone()).unwrap_or_default(),
        move || outputs_source.state::<OutputsStore>().snapshot(),
        move |id| {
            size_source
                .try_state::<NativeOutputs>()
                .and_then(|n| n.canvas_size(id))
                .unwrap_or((1920, 1080))
        },
        fitter,
        move |scenes, plan, max_sub_steps| {
            captures.set_active(&plan.captures);
            media.set_ambient(&plan.ambient, &plan.prepared_ambient);
            media.prepare(plan.foreground.as_deref());
            if let Some(native) = outputs.try_state::<NativeOutputs>() {
                for (id, scene) in scenes {
                    if let Some(feeds) = outputs.try_state::<Feeds>() {
                        if let Some(notice) = feeds.0.write_text(&id, &scene_text(&scene)) {
                            notify(&outputs, &notice.title, &notice.message);
                        }
                    }
                    native.set_scene(&id, scene);
                }
                native.preload(&plan.images);
            }
            let _ = outputs.emit_to("main", "output:sub-steps", serde_json::json!({ "count": max_sub_steps }));
        },
    )?;

    let refreshed = feed.clone();
    let mut events = channels.events.subscribe();
    tauri::async_runtime::spawn(async move {
        while let Ok(_) | Err(RecvError::Lagged(_)) = events.recv().await {
            refreshed.refresh();
        }
    });
    Ok(feed)
}

fn remember_projection_size(projection: &Window, config: Arc<RwLock<AppConfig>>) {
    projection.on_window_event(move |event| {
        if let tauri::WindowEvent::Resized(size) = event {
            if let Ok(mut config) = config.write() {
                config.projection_size = Some((size.width, size.height));
            }
        }
    });
}
