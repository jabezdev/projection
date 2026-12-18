pub mod display_names;
pub mod displays;
pub mod feeds;
pub mod media;
pub mod monitor_window;
pub mod outputs_store;
pub mod scene;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use render_engine::{
    MonitorSpec, OutputRole, OutputSpec, OutputTransform, OverlayPattern, PreviewTarget, RenderEngine, Scene, Snapshot, TestPatternSource, VideoFrames,
};
use tauri::{Emitter, Manager, Runtime, Window};

pub fn prepare_platform() {
    #[cfg(target_os = "linux")]
    if std::env::var("GDK_BACKEND").as_deref() != Ok("x11") {
        log::warn!("Native outputs require XWayland on Linux; setting GDK_BACKEND=x11");
        std::env::set_var("GDK_BACKEND", "x11");
    }
}

pub struct NativeOutputs(Mutex<Option<RenderEngine>>);

impl NativeOutputs {
    pub fn add_output(&self, spec: OutputSpec) -> anyhow::Result<()> {
        let guard = self.0.lock().map_err(|_| anyhow::anyhow!("native outputs poisoned"))?;
        guard.as_ref().ok_or_else(|| anyhow::anyhow!("Native outputs have shut down"))?.add_output(spec)
    }

    pub fn add_feed(&self, spec: render_engine::FeedSpec) -> anyhow::Result<()> {
        let guard = self.0.lock().map_err(|_| anyhow::anyhow!("native outputs poisoned"))?;
        guard.as_ref().ok_or_else(|| anyhow::anyhow!("Native outputs have shut down"))?.add_feed(spec)
    }

    pub fn remove_output(&self, id: &str) {
        if let Ok(guard) = self.0.lock() {
            if let Some(engine) = guard.as_ref() {
                engine.remove_output(id);
            }
        }
    }

    pub fn resize(&self, id: &str, width: u32, height: u32) {
        if let Ok(guard) = self.0.lock() {
            if let Some(engine) = guard.as_ref() {
                engine.resize(id, width, height);
            }
        }
    }

    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub fn redraw(&self, id: &str) {
        if let Ok(guard) = self.0.lock() {
            if let Some(engine) = guard.as_ref() {
                engine.redraw(id);
            }
        }
    }

    pub fn set_shown(&self, id: &str, shown: bool) {
        if let Ok(guard) = self.0.lock() {
            if let Some(engine) = guard.as_ref() {
                engine.set_shown(id, shown);
            }
        }
    }

    pub fn set_aspect(&self, id: &str, aspect: Option<(u32, u32)>) {
        if let Ok(guard) = self.0.lock() {
            if let Some(engine) = guard.as_ref() {
                engine.set_aspect(id, aspect);
            }
        }
    }

    pub fn set_canvas(&self, id: &str, canvas: Option<(u32, u32)>) {
        if let Ok(guard) = self.0.lock() {
            if let Some(engine) = guard.as_ref() {
                engine.set_canvas(id, canvas);
            }
        }
    }

    pub fn set_transform(&self, id: &str, transform: OutputTransform) {
        if let Ok(guard) = self.0.lock() {
            if let Some(engine) = guard.as_ref() {
                engine.set_transform(id, transform);
            }
        }
    }

    pub fn set_pattern(&self, id: &str, pattern: OverlayPattern) {
        if let Ok(guard) = self.0.lock() {
            if let Some(engine) = guard.as_ref() {
                engine.set_pattern(id, pattern);
            }
        }
    }

    pub fn canvas_size(&self, id: &str) -> Option<(u32, u32)> {
        self.0.lock().ok()?.as_ref()?.canvas_size(id)
    }

    pub fn set_scene(&self, id: &str, scene: Scene) {
        if let Ok(guard) = self.0.lock() {
            if let Some(engine) = guard.as_ref() {
                engine.set_scene(id, scene);
            }
        }
    }

    pub fn fonts(&self) -> Option<Arc<render_engine::Fonts>> {
        self.0.lock().ok()?.as_ref().map(|engine| engine.fonts())
    }

    pub fn preload(&self, images: &[String]) {
        if let Ok(guard) = self.0.lock() {
            if let Some(engine) = guard.as_ref() {
                engine.preload(images);
            }
        }
    }

    pub fn preview_style(&self, scene: Scene) {
        if let Ok(guard) = self.0.lock() {
            if let Some(engine) = guard.as_ref() {
                engine.preview_style(scene);
            }
        }
    }

    pub fn add_monitor(&self, spec: MonitorSpec) -> anyhow::Result<()> {
        let guard = self.0.lock().map_err(|_| anyhow::anyhow!("native outputs poisoned"))?;
        guard.as_ref().ok_or_else(|| anyhow::anyhow!("Native outputs have shut down"))?.add_monitor(spec)
    }

    pub fn set_monitor(&self, id: &str, size: Option<(u32, u32)>) {
        if let Ok(guard) = self.0.lock() {
            if let Some(engine) = guard.as_ref() {
                engine.set_monitor(id, size);
            }
        }
    }

    pub fn shutdown(&self) {
        let engine = self.0.lock().ok().and_then(|mut guard| guard.take());
        if let Some(mut engine) = engine {
            engine.shutdown();
            log::info!("Native outputs shut down");
        }
    }
}

#[derive(Default)]
pub struct PreviewStore(Mutex<HashMap<String, (u64, Snapshot)>>);

impl PreviewStore {
    pub fn jpeg(&self, label: &str) -> Option<Vec<u8>> {
        self.0.lock().ok()?.get(label).map(|(_, snapshot)| snapshot.jpeg.clone())
    }

    fn store(&self, target: &PreviewTarget, snapshot: Snapshot) -> u64 {
        let mut previews = self.0.lock().expect("previews poisoned");
        let key = target.label().to_string();
        let revision = previews.get(&key).map_or(1, |(revision, _)| revision + 1);
        previews.insert(key, (revision, snapshot));
        revision
    }
}

#[cfg(target_os = "linux")]
fn keep_gtk_from_painting<R: Runtime>(window: &Window<R>, id: String, handle: tauri::AppHandle<R>) -> anyhow::Result<()> {
    use gtk::prelude::WidgetExt;
    let gtk_window = window.gtk_window()?;
    gtk_window.set_app_paintable(true);
    gtk_window.connect_draw(move |_, _| {
        if let Some(outputs) = handle.try_state::<NativeOutputs>() {
            outputs.redraw(&id);
        }
        gtk::glib::Propagation::Stop
    });
    gtk_window.queue_draw();
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn refullscreen_on_map<R: Runtime>(window: &Window<R>, wants_fullscreen: impl Fn() -> bool + 'static) -> anyhow::Result<()> {
    use gtk::prelude::{GtkWindowExt, WidgetExtManual};
    window.gtk_window()?.connect_map_event(move |window, _| {
        if wants_fullscreen() {
            window.fullscreen();
        }
        gtk::glib::Propagation::Proceed
    });
    Ok(())
}

pub fn build_output_window<R: Runtime, M: Manager<R>>(manager: &M, label: &str, title: &str, (width, height): (u32, u32)) -> tauri::Result<Window<R>> {
    tauri::window::WindowBuilder::new(manager, label)
        .title(title)
        .visible(false)
        .decorations(false)
        .shadow(false)
        .skip_taskbar(true)
        .inner_size(width as f64, height as f64)
        .build()
}

pub fn wire_window_events(app: &tauri::AppHandle, window: &Window, id: String) -> anyhow::Result<()> {
    #[cfg(target_os = "linux")]
    {
        keep_gtk_from_painting(window, id.clone(), app.clone())?;
        let handle = app.clone();
        let label = id.clone();
        refullscreen_on_map(window, move || {
            handle.try_state::<displays::OutputRoutes>().is_some_and(|routes| routes.wants_fullscreen_now(&handle, &label))
        })?;
    }
    let handle = app.clone();
    let output_window = window.clone();
    window.on_window_event(move |event| match event {
        tauri::WindowEvent::Resized(size) => {
            handle.state::<NativeOutputs>().resize(&id, size.width, size.height);
            let _ = handle.emit_to("main", "output:resized", displays::content_size(&output_window, *size));
        }
        tauri::WindowEvent::ScaleFactorChanged { new_inner_size, .. } => {
            handle.state::<NativeOutputs>().resize(&id, new_inner_size.width, new_inner_size.height);
            let _ = handle.emit_to("main", "output:resized", displays::content_size(&output_window, *new_inner_size));
        }
        tauri::WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            if let Some(routes) = handle.try_state::<displays::OutputRoutes>() {
                if routes.is_shown(&id) {
                    routes.set_shown(&id, false);
                    let _ = displays::present_output(&handle, &id);
                    let _ = handle.emit("output:shown", routes.any_shown());
                    let _ = handle.emit_to("main", "output:displays-changed", ());
                }
            }
        }
        _ => {}
    });
    Ok(())
}

pub fn attach_output_window(app: &tauri::AppHandle, window: &Window, id: &str, role: OutputRole) -> anyhow::Result<()> {
    #[cfg(target_os = "linux")]
    gtk::prelude::WidgetExt::realize(&window.gtk_window()?);
    let size = window.inner_size()?;
    let spec = OutputSpec {
        id: id.to_string(),
        role,
        target: Box::new(window.clone()),
        width: size.width,
        height: size.height,
        stall: None,
    };
    app.state::<NativeOutputs>().add_output(spec)?;
    wire_window_events(app, window, id.to_string())
}

pub fn start(app: &tauri::App, windows: &[(Window, String, OutputRole)], frames: Arc<dyn VideoFrames>) -> anyhow::Result<()> {
    let frames: Arc<dyn VideoFrames> = if std::env::var("MAGI_TEST_PATTERN").as_deref() == Ok("1") {
        Arc::new(TestPatternSource::new(960, 540))
    } else {
        frames
    };
    let stall = std::env::var("MAGI_CONFIDENCE_STALL_MS")
        .ok()
        .and_then(|ms| ms.parse().ok())
        .map(Duration::from_millis);

    let mut specs = Vec::new();
    for (window, id, role) in windows {
        #[cfg(target_os = "linux")]
        gtk::prelude::WidgetExt::realize(&window.gtk_window()?);
        let size = window.inner_size()?;
        specs.push(OutputSpec {
            id: id.clone(),
            role: *role,
            target: Box::new(window.clone()),
            width: size.width,
            height: size.height,
            stall: if *role == OutputRole::Confidence { stall } else { None },
        });
    }
    let engine = RenderEngine::start(specs, frames)?;
    app.manage(PreviewStore::default());
    app.manage(monitor_window::Monitors::default());
    let handle = app.handle().clone();
    engine.start_previews(Box::new(move |target, snapshot| {
        let (width, height) = (snapshot.width, snapshot.height);
        log::debug!("{} preview: {width}x{height}, {} bytes", target.label(), snapshot.jpeg.len());
        if let (PreviewTarget::Output(id), Some(feeds)) = (&target, handle.try_state::<feeds::Feeds>()) {
            if feeds.0.wants_still(id) {
                feeds.0.store().publish_still(id, snapshot.jpeg.clone());
            }
        }
        let revision = handle.state::<PreviewStore>().store(&target, snapshot);
        let event = serde_json::json!({ "target": target.label(), "revision": revision, "width": width, "height": height });
        let _ = handle.emit_to("main", "output:preview", event);
    }))?;
    let handle = app.handle().clone();
    engine.on_status(Box::new(move |id, loading| {
        let _ = handle.emit_to("main", "output:status", serde_json::json!({ "target": id, "loading": loading }));
    }));
    if let Some(store) = app.try_state::<outputs_store::OutputsStore>() {
        for def in &store.snapshot().outputs {
            engine.set_transform(&def.id, outputs_store::transform_for(def));
        }
    }
    app.manage(NativeOutputs(Mutex::new(Some(engine))));

    for (window, id, _) in windows {
        wire_window_events(app.handle(), window, id.clone())?;
    }
    Ok(())
}
