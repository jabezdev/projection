use std::path::PathBuf;
use std::sync::Arc;

use feeds::{FeedHub, FeedStatus};
use protocol::{OutputDef, OutputsConfig};
use render_engine::{Display, Scene};
use serde::Serialize;
use tauri::{Emitter, Manager};

use super::outputs_store::{role_for_kind, OutputsStore};
use super::NativeOutputs;
use crate::settings::ConfigStore;

pub struct Feeds(pub Arc<FeedHub>);

pub fn spec_for(def: &OutputDef, hub: &Arc<FeedHub>) -> Option<render_engine::FeedSpec> {
    let feed = def.feed.as_ref()?;
    Some(render_engine::FeedSpec {
        id: def.id.clone(),
        role: role_for_kind(def.kind),
        width: feed.width,
        height: feed.height,
        fps: feed.fps,
        backdrop: feed.backdrop_rgba(),
        straight_alpha: feed.straight_alpha,
        sink: hub.sink(),
    })
}

pub fn scene_text(scene: &Scene) -> String {
    match scene {
        Scene::Main(main) if main.display == Display::Live => main.text.clone(),
        _ => String::new(),
    }
}

pub fn start_all(app: &tauri::AppHandle, config: &OutputsConfig) {
    let Some(feeds) = app.try_state::<Feeds>() else { return };
    let Some(native) = app.try_state::<NativeOutputs>() else { return };
    for def in config.feeds() {
        if let Some(spec) = spec_for(def, &feeds.0) {
            if let Err(e) = native.add_feed(spec) {
                log::error!("Starting the {} feed: {e:#}", def.name);
                notify(app, &format!("{} could not start", def.name), "Its picture is not being made. Restart PALTO, or remove the feed in Settings, Outputs.");
            }
        }
    }
    sync(app, config);
}

pub fn restart(app: &tauri::AppHandle, def: &OutputDef) -> anyhow::Result<()> {
    let (Some(feeds), Some(native)) = (app.try_state::<Feeds>(), app.try_state::<NativeOutputs>()) else { return Ok(()) };
    match spec_for(def, &feeds.0) {
        Some(spec) => native.add_feed(spec),
        None => Ok(()),
    }
}

pub fn notify(app: &tauri::AppHandle, title: &str, message: &str) {
    let _ = app.emit_to("main", "output:feed-notice", serde_json::json!({ "title": title, "message": message }));
}

pub fn sync(app: &tauri::AppHandle, config: &OutputsConfig) {
    let Some(feeds) = app.try_state::<Feeds>() else { return };
    for notice in feeds.0.apply(config) {
        notify(app, &notice.title, &notice.message);
    }
}

pub fn default_folder() -> PathBuf {
    dirs::video_dir().or_else(dirs::home_dir).unwrap_or_default().join("PALTO")
}

pub fn fresh_key() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

pub fn with_share_key(mut def: OutputDef) -> OutputDef {
    if let Some(share) = def.share.as_mut() {
        if share.validate().is_err() {
            share.key = fresh_key();
        }
    }
    def
}

#[derive(Serialize)]
pub struct OutputLinks {
    pub browser: String,
    pub phone: Vec<String>,
    pub qr_svg: Option<String>,
    pub phone_ready: bool,
}

#[tauri::command]
pub fn get_feed_status(feeds: tauri::State<Feeds>) -> Vec<FeedStatus> {
    feeds.0.statuses()
}

#[tauri::command]
pub fn start_recording(feeds: tauri::State<Feeds>, store: tauri::State<OutputsStore>, output: String) -> Result<String, String> {
    let def = store.get(&output).ok_or("That output no longer exists")?;
    feeds.0.start_recording(&def, &default_folder()).map(|path| path.display().to_string())
}

#[tauri::command]
pub fn stop_recording(feeds: tauri::State<Feeds>, output: String) -> Result<String, String> {
    feeds.0.stop_recording(&output).map(|path| path.display().to_string())
}

#[tauri::command]
pub fn get_output_links(store: tauri::State<OutputsStore>, config: tauri::State<ConfigStore>, output: String) -> Result<OutputLinks, String> {
    let def = store.get(&output).ok_or("That output no longer exists")?;
    let key = def.share.as_ref().map(|s| s.key.clone()).filter(|k| !k.is_empty()).ok_or("Turn on sharing for this output first")?;
    let config = config.get();
    let path = format!("/output/{}?key={key}", def.id);
    let phone: Vec<String> = if config.lan_enabled {
        network_server::mdns::lan_addresses().into_iter().map(|ip| format!("http://{ip}:{}{path}&view=phone", config.ws_port)).collect()
    } else {
        Vec::new()
    };
    Ok(OutputLinks {
        browser: format!("http://127.0.0.1:{}{path}", config.ws_port),
        qr_svg: phone.first().and_then(|url| network_server::qr_svg(url)),
        phone_ready: config.lan_enabled,
        phone,
    })
}

#[cfg(test)]
mod tests {
    use protocol::{OutputKind, ShareDef};
    use render_engine::MainScene;

    use super::*;

    #[test]
    fn only_words_on_air_are_written_to_the_text_file() {
        let live = Scene::Main(MainScene { text: "Amazing grace".into(), display: Display::Live, ..Default::default() });
        let black = Scene::Main(MainScene { text: "Amazing grace".into(), display: Display::Black, ..Default::default() });
        assert_eq!(scene_text(&live), "Amazing grace");
        assert_eq!(scene_text(&black), "");
    }

    #[test]
    fn sharing_gets_a_fresh_unguessable_key_only_when_missing() {
        let mut def = OutputDef::new_feed("output-3", "Feed", OutputKind::Audience);
        assert!(with_share_key(def.clone()).share.is_none());
        def.share = Some(ShareDef::default());
        let keyed = with_share_key(def);
        let key = keyed.share.as_ref().unwrap().key.clone();
        assert_eq!(key.len(), 32);
        assert_eq!(with_share_key(keyed).share.unwrap().key, key);
        assert_ne!(fresh_key(), fresh_key());
    }

    #[test]
    fn a_feed_spec_follows_the_feed_settings() {
        let hub = Arc::new(FeedHub::new());
        let mut def = OutputDef::new_feed("output-3", "Strip", OutputKind::LowerThird);
        let feed = def.feed.as_mut().unwrap();
        feed.backdrop = protocol::Backdrop::Chroma;
        feed.fps = 25;
        let spec = spec_for(&def, &hub).unwrap();
        assert_eq!((spec.width, spec.height, spec.fps, spec.backdrop), (1920, 360, 25, [0, 255, 0, 255]));
        assert!(spec_for(&OutputDef::new("projection", "Projection", OutputKind::Audience), &hub).is_none());
    }
}
