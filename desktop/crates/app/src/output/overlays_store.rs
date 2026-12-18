use std::path::{Path, PathBuf};
use std::sync::Mutex;

use network_server::mdns;
use network_server::signage::{self, SignageAlert, SignagePayload, SignageSlide};
use protocol::{
    AnnouncementControl, AudienceMessageRequest, DisplayMode, EngineCommand, EngineSnapshot, MessageHistoryEntry,
    MessageSeverity, MessageStyle, OutputConfig, OverlaysConfig,
};
use serde::Serialize;
use tauri::{Emitter, Manager};

use crate::output::scene::SceneFeed;
use crate::remote::RemoteState;
use crate::settings::{load_or_set_aside, write_atomic, ConfigStore};
use crate::{now_ms, AppState};

pub const FILENAME: &str = "overlays.json";

pub struct OverlaysStore {
    pub config: Mutex<OverlaysConfig>,
    pub path: PathBuf,
}

impl OverlaysStore {
    pub fn load(dir: &Path, now_ms: i64) -> (Self, Option<PathBuf>) {
        let path = dir.join(FILENAME);
        let loaded = load_or_set_aside::<OverlaysConfig>(&path, now_ms);
        let repaired = loaded.value.repaired();
        (Self { config: Mutex::new(repaired), path }, loaded.set_aside)
    }

    pub fn snapshot(&self) -> OverlaysConfig {
        self.config.lock().map(|c| c.clone()).unwrap_or_default()
    }
}

pub fn build_signage_payload(overlays: &OverlaysConfig, output: &OutputConfig, snapshot: &EngineSnapshot) -> SignagePayload {
    let settings = &overlays.signage;
    let selected_loop = settings
        .loop_id
        .as_deref()
        .and_then(|id| overlays.announcements.iter().find(|l| l.id == id))
        .or_else(|| overlays.announcements.first());
    let slides = selected_loop
        .map(|l| {
            l.enabled_slides()
                .into_iter()
                .map(|s| {
                    let path = s.image_path.as_deref().map(str::trim).filter(|p| !p.is_empty());
                    let has_image = path.is_some_and(|p| signage::content_type_for_image(Path::new(p)).is_some());
                    SignageSlide {
                        id: s.id.clone(),
                        title: s.title.clone(),
                        body: s.body.clone(),
                        has_image,
                        duration_secs: s.duration_secs,
                        image_path: path.map(ToString::to_string),
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let logo_trim = output.logo_path.trim();
    let logo_available = !logo_trim.is_empty() && signage::content_type_for_image(Path::new(logo_trim)).is_some();
    let program = &snapshot.program_state;
    let alert = if settings.show_alerts && !program.cleared.messages {
        program.audience_message.as_ref().map(|m| SignageAlert {
            text: m.text.clone(),
            severity: match m.severity {
                MessageSeverity::Normal => "normal",
                MessageSeverity::Notice => "notice",
                MessageSeverity::Urgent => "urgent",
            }
            .into(),
            style: match m.style {
                MessageStyle::Banner => "banner",
                MessageStyle::Ticker => "ticker",
                MessageStyle::Corner => "corner",
            }
            .into(),
        })
    } else {
        None
    };
    SignagePayload {
        enabled: settings.enabled,
        title: settings.title.clone(),
        tagline: settings.tagline.clone(),
        show_clock: settings.show_clock,
        clock_24h: settings.clock_24h,
        show_logo: settings.show_logo,
        logo_available,
        logo_path: logo_available.then(|| logo_trim.to_string()),
        show_live_status: settings.show_live_status,
        mirror_live: settings.mirror_live,
        service_title: snapshot.service.as_ref().map(|s| s.service.title.clone()),
        live_text: if program.cleared.slide { String::new() } else { program.active_text.clone() },
        live_caption: if program.cleared.slide { String::new() } else { program.active_caption.clone() },
        display: match program.display {
            DisplayMode::Live => "live",
            DisplayMode::Clear => "clear",
            DisplayMode::Black => "black",
            DisplayMode::Logo => "logo",
        }
        .into(),
        interval_secs: selected_loop.map_or(8, |l| l.interval_secs),
        shuffle: selected_loop.is_some_and(|l| l.shuffle),
        slides,
        alert,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SignageStatus {
    pub enabled: bool,
    pub listening: bool,
    pub error: Option<String>,
    pub name_url: String,
    pub address_urls: Vec<String>,
    pub qr_svg: Option<String>,
}

fn notify_changed(app: &tauri::AppHandle, config: &OverlaysConfig) {
    if let Some(feed) = app.try_state::<SceneFeed>() {
        feed.refresh();
    }
    if let (Some(remote), Some(app_cfg)) = (app.try_state::<RemoteState>(), app.try_state::<ConfigStore>()) {
        remote.apply_with_signage(&app_cfg.get(), config.signage.enabled);
    }
    let _ = app.emit("overlays:changed", config);
}

#[tauri::command]
pub fn get_overlays_config(store: tauri::State<OverlaysStore>) -> OverlaysConfig {
    store.snapshot()
}

#[tauri::command]
pub fn save_overlays_config(app: tauri::AppHandle, store: tauri::State<OverlaysStore>, config: OverlaysConfig) -> Result<OverlaysConfig, String> {
    let repaired = config.repaired();
    repaired.validate()?;
    {
        let mut guard = store.config.lock().map_err(|e| e.to_string())?;
        write_atomic(&store.path, &repaired).map_err(|e| format!("Saving overlays: {e}"))?;
        *guard = repaired.clone();
    }
    notify_changed(&app, &repaired);
    Ok(repaired)
}

#[tauri::command]
pub fn send_audience_message(
    app: tauri::AppHandle,
    store: tauri::State<OverlaysStore>,
    state: tauri::State<AppState>,
    mut message: AudienceMessageRequest,
    template_id: Option<String>,
    immediate: bool,
) -> Result<OverlaysConfig, String> {
    message.text = message.text.trim().to_string();
    if message.text.is_empty() {
        return Err("Enter a message to show".into());
    }
    let sent_at = now_ms();
    if message.id.trim().is_empty() {
        message.id = format!("msg-{sent_at}");
    }
    let entry = MessageHistoryEntry {
        text: message.text.clone(),
        template_id,
        style: message.style,
        position: message.position,
        severity: message.severity,
        duration_secs: (message.duration_ms / 1000) as u32,
        ticker_passes: message.ticker_passes,
        ticker_speed: message.ticker_speed,
        targets: message.targets.clone(),
        sent_at_ms: sent_at,
    };
    let next = {
        let mut guard = store.config.lock().map_err(|e| e.to_string())?;
        guard.record_history(entry);
        write_atomic(&store.path, &*guard).map_err(|e| format!("Saving message history: {e}"))?;
        guard.clone()
    };
    state.send(EngineCommand::ShowAudienceMessage { message, immediate })?;
    let _ = app.emit("overlays:changed", &next);
    Ok(next)
}

#[tauri::command]
pub fn dismiss_audience_message(state: tauri::State<AppState>) -> Result<(), String> {
    state.send(EngineCommand::DismissAudienceMessage)
}

#[tauri::command]
pub fn remove_queued_message(state: tauri::State<AppState>, id: String) -> Result<(), String> {
    state.send(EngineCommand::RemoveQueuedMessage { id })
}

#[tauri::command]
pub fn clear_audience_queue(state: tauri::State<AppState>) -> Result<(), String> {
    state.send(EngineCommand::ClearAudienceQueue)
}

#[tauri::command]
pub fn toggle_prop(store: tauri::State<OverlaysStore>, state: tauri::State<AppState>, prop_id: String) -> Result<(), String> {
    let config = store.snapshot();
    let prop = config.props.iter().find(|p| p.id == prop_id).ok_or("That prop no longer exists")?;
    let active = {
        let snap = state.snapshot.read().map_err(|_| "snapshot poisoned")?;
        snap.program_state.active_props.iter().any(|p| p.prop_id == prop_id)
    };
    state.send(EngineCommand::SetPropActive {
        prop_id,
        active: !active,
        locked: prop.locked,
        auto_clear_ms: prop.auto_clear_secs.map(|s| s as u64 * 1000),
    })
}

#[tauri::command]
pub fn clear_props(state: tauri::State<AppState>, include_locked: bool) -> Result<(), String> {
    state.send(EngineCommand::ClearProps { include_locked })
}

#[tauri::command]
pub fn start_announcement_loop(store: tauri::State<OverlaysStore>, state: tauri::State<AppState>, loop_id: String) -> Result<(), String> {
    let config = store.snapshot();
    let loop_def = config.announcements.iter().find(|l| l.id == loop_id).ok_or("That announcement loop no longer exists")?;
    let slides = loop_def.enabled_slides();
    if slides.is_empty() {
        return Err("Add or enable at least one slide in this announcement loop first.".into());
    }
    state.send(EngineCommand::StartAnnouncement {
        loop_id: loop_def.id.clone(),
        slide_count: slides.len(),
        interval_ms: loop_def.interval_secs.max(2) as u64 * 1000,
        slide_durations_ms: loop_def.slide_durations_ms(),
        shuffle: loop_def.shuffle,
        stop_on_cue: loop_def.stop_on_cue,
        targets: loop_def.targets.clone(),
    })
}

#[tauri::command]
pub fn control_announcement_loop(state: tauri::State<AppState>, loop_id: String, action: AnnouncementControl) -> Result<(), String> {
    state.send(EngineCommand::AnnouncementAction { loop_id, action })
}

#[tauri::command]
pub fn get_signage_status(store: tauri::State<OverlaysStore>, remote: tauri::State<RemoteState>, config: tauri::State<ConfigStore>) -> Result<SignageStatus, String> {
    let overlays = store.snapshot();
    let app_cfg = config.get();
    let server = remote.server.lock().map_err(|e| e.to_string())?.clone();
    let address_urls: Vec<String> = if overlays.signage.enabled {
        mdns::lan_addresses().into_iter().map(|ip| format!("http://{ip}:{}/signage", app_cfg.ws_port)).collect()
    } else {
        Vec::new()
    };
    let name_url = format!("http://{}:{}/signage", mdns::HOSTNAME, app_cfg.ws_port);
    let qr_svg = address_urls.first().and_then(|url| network_server::qr_svg(url));
    Ok(SignageStatus {
        enabled: overlays.signage.enabled,
        listening: server.listening.is_some(),
        error: server.error,
        name_url,
        address_urls,
        qr_svg,
    })
}
