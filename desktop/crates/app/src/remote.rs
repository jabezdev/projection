use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime};

use network_server::mdns::{self, Advert, Advertiser};
use network_server::osc::{OscArg, OscListen, OscStatus};
use network_server::pairing::Pairing;
use network_server::{Identity, Listen, ServerStatus};
use protocol::{Action, Role};
use serde::{Deserialize, Serialize};
use tokio::sync::watch;

use crate::settings::{AppConfig, ConfigStore};

pub struct RemoteState {
    pub pairing: Arc<Pairing>,
    pub listen: watch::Sender<Listen>,
    pub server: Arc<Mutex<ServerStatus>>,
    pub osc: watch::Sender<OscListen>,
    pub osc_status: Arc<Mutex<OscStatus>>,
    pub advertiser: Advertiser,
}

pub fn listen(config: &AppConfig) -> Listen {
    Listen { lan: config.lan_enabled, feed: config.feed_enabled, port: config.ws_port }
}

pub fn identity() -> Identity {
    Identity { name: sysinfo::System::host_name().ok().filter(|n| !n.is_empty()).unwrap_or_else(|| "PALTO".into()), version: env!("CARGO_PKG_VERSION").into() }
}

pub fn osc_listen(config: &AppConfig) -> OscListen {
    OscListen {
        enabled: config.osc_enabled,
        lan: config.lan_enabled,
        port: config.osc_port,
        allowed: config.osc_allowed.iter().filter_map(|ip| ip.parse().ok()).collect(),
    }
}

impl RemoteState {
    pub fn stop_advertising(&self) {
        self.advertiser.set(None);
    }

    pub fn apply(&self, config: &AppConfig) {
        self.listen.send_replace(listen(config));
        self.osc.send_replace(osc_listen(config));
        self.advertiser.set(Some(Advert { port: config.ws_port, remote: config.lan_enabled, feed: config.feed_enabled }));
    }
}

fn osc_value(arg: &OscArg) -> serde_json::Value {
    match arg {
        OscArg::Int(n) => serde_json::json!(n),
        OscArg::Float(f) => serde_json::json!(f),
        OscArg::Str(s) => serde_json::json!(s),
        OscArg::Bool(b) => serde_json::json!(b),
    }
}

pub fn osc_action(address: &str, args: &[OscArg]) -> Result<Option<Action>, String> {
    let Some(name) = address.strip_prefix("/palto/") else { return Err(format!("{address} is not a PALTO address")) };
    if args.first().is_some_and(OscArg::is_release) {
        return Ok(None);
    }
    let values: Vec<serde_json::Value> = args.iter().map(osc_value).collect();
    Action::from_parts(name, &values).map(Some)
}

#[derive(Serialize)]
pub struct DeviceInfo {
    id: String,
    name: String,
    role: Role,
    paired_ms: i64,
    last_seen_ms: i64,
}

#[derive(Serialize)]
pub struct OscInfo {
    enabled: bool,
    port: u16,
    allowed: Vec<String>,
    listening: bool,
    error: Option<String>,
    last: Option<(String, String, u64, bool)>,
}

#[derive(Serialize)]
pub struct RemoteStatus {
    lan_enabled: bool,
    port: u16,
    listening: bool,
    error: Option<String>,
    remote_clients: usize,
    name_url: String,
    address_urls: Vec<String>,
    qr_svg: Option<String>,
    pairing_code: Option<String>,
    pairing_role: Option<Role>,
    pairing_seconds_left: u64,
    devices: Vec<DeviceInfo>,
    osc: OscInfo,
    feed: FeedInfo,
}

#[derive(Serialize)]
pub struct FeedInfo {
    enabled: bool,
    name: String,
    clients: Vec<String>,
}

#[tauri::command]
pub fn get_remote_status(remote: tauri::State<RemoteState>, config: tauri::State<ConfigStore>) -> Result<RemoteStatus, String> {
    let config = config.get();
    let server = remote.server.lock().map_err(|e| e.to_string())?.clone();
    let address_urls: Vec<String> = if config.lan_enabled {
        mdns::lan_addresses().into_iter().map(|ip| format!("http://{ip}:{}/", config.ws_port)).collect()
    } else {
        Vec::new()
    };
    let code = remote.pairing.code(Instant::now());
    let osc = remote.osc_status.lock().map_err(|e| e.to_string())?.clone();
    let scan_url = address_urls.first().map(|url| code.as_ref().map_or_else(|| url.clone(), |(code, ..)| format!("{url}?code={code}")));
    Ok(RemoteStatus {
        lan_enabled: config.lan_enabled,
        port: config.ws_port,
        listening: server.listening.is_some(),
        error: server.error,
        remote_clients: server.remote_clients,
        feed: FeedInfo { enabled: config.feed_enabled, name: identity().name, clients: server.feed_clients.iter().map(|peer| peer.ip().to_string()).collect() },
        name_url: format!("http://{}:{}/", mdns::HOSTNAME, config.ws_port),
        qr_svg: scan_url.as_deref().and_then(network_server::qr_svg),
        address_urls,
        pairing_code: code.as_ref().map(|(code, ..)| code.clone()),
        pairing_role: code.as_ref().map(|(.., role)| *role),
        pairing_seconds_left: code.map_or(0, |(_, left, _)| left.as_secs()),
        devices: remote
            .pairing
            .devices()
            .into_iter()
            .map(|d| DeviceInfo { id: d.id, name: d.name, role: d.role, paired_ms: d.paired_ms, last_seen_ms: d.last_seen_ms })
            .collect(),
        osc: OscInfo {
            enabled: config.osc_enabled,
            port: config.osc_port,
            allowed: config.osc_allowed.clone(),
            listening: osc.listening.is_some(),
            error: osc.error,
            last: osc.last.map(|(from, address, at, refused)| {
                let ago = SystemTime::now().duration_since(at).map_or(0, |d| d.as_millis() as u64);
                (from.to_string(), address, ago, refused)
            }),
        },
    })
}

#[derive(Deserialize)]
pub struct RemoteSettings {
    lan_enabled: bool,
    #[serde(default)]
    feed_enabled: bool,
    port: u16,
    osc_enabled: bool,
    osc_port: u16,
    osc_allowed: Vec<String>,
}

fn check_port(port: u16, what: &str) -> Result<(), String> {
    if port < 1024 {
        return Err(format!("Choose a {what} port from 1024 to 65535"));
    }
    Ok(())
}

#[tauri::command]
pub fn set_remote_settings(remote: tauri::State<RemoteState>, config: tauri::State<ConfigStore>, settings: RemoteSettings) -> Result<(), String> {
    check_port(settings.port, "remote")?;
    check_port(settings.osc_port, "OSC")?;
    if settings.osc_enabled && settings.osc_port == settings.port {
        return Err("Use different ports for the remote and OSC".into());
    }
    let mut allowed = Vec::new();
    for entry in settings.osc_allowed.iter().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        let ip: IpAddr = entry.parse().map_err(|_| format!("{entry} is not an IP address (for example 192.168.1.30)"))?;
        allowed.push(ip.to_string());
    }
    let saved = config.update(|c| {
        c.lan_enabled = settings.lan_enabled;
        c.feed_enabled = settings.feed_enabled;
        c.ws_port = settings.port;
        c.osc_enabled = settings.osc_enabled;
        c.osc_port = settings.osc_port;
        c.osc_allowed = allowed;
    })?;
    log::info!("Remote settings: LAN {}, OBS feed {}, port {}, OSC {} on {}", saved.lan_enabled, saved.feed_enabled, saved.ws_port, saved.osc_enabled, saved.osc_port);
    remote.apply(&saved);
    Ok(())
}

#[tauri::command]
pub fn start_pairing(remote: tauri::State<RemoteState>, role: Option<Role>) -> String {
    remote.pairing.start(Instant::now(), role.unwrap_or_default())
}

#[tauri::command]
pub fn set_device_role(remote: tauri::State<RemoteState>, id: String, role: Role) -> Result<(), String> {
    remote.pairing.set_role(&id, role)
}

#[tauri::command]
pub fn create_api_token(remote: tauri::State<RemoteState>, name: String, role: Role) -> Result<String, String> {
    remote.pairing.create_token(&name, role, crate::now_ms())
}

#[tauri::command]
pub fn stop_pairing(remote: tauri::State<RemoteState>) {
    remote.pairing.stop();
}

#[tauri::command]
pub fn remove_remote_device(remote: tauri::State<RemoteState>, id: String) -> Result<(), String> {
    remote.pairing.remove(&id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn osc_addresses_name_actions() {
        assert_eq!(osc_action("/palto/next", &[]), Ok(Some(Action::Next)));
        assert_eq!(osc_action("/palto/prev", &[]), Ok(Some(Action::Previous)));
        assert_eq!(osc_action("/palto/play_pause", &[OscArg::Int(1)]), Ok(Some(Action::PlayPause)));
        assert_eq!(osc_action("/palto/black", &[OscArg::Int(1)]), Ok(Some(Action::Black { on: None })), "a button press toggles");
        assert_eq!(osc_action("/palto/black/on", &[]), Ok(Some(Action::Black { on: Some(true) })), "an address can say the state");
        assert_eq!(osc_action("/palto/freeze/off", &[OscArg::Float(1.0)]), Ok(Some(Action::Freeze { on: Some(false) })));
        assert_eq!(osc_action("/palto/black", &[OscArg::Float(0.0)]), Ok(None), "a release does nothing");
        assert_eq!(osc_action("/palto/timer_start", &[OscArg::Int(300)]), Ok(Some(Action::TimerStart { seconds: 300 })));
        assert_eq!(osc_action("/palto/stage_message", &[OscArg::Str("Wrap up".into())]), Ok(Some(Action::StageMessage { text: "Wrap up".into() })));
        assert!(osc_action("/palto/explode", &[]).is_err());
        assert!(osc_action("/other/next", &[]).is_err());
    }
}
