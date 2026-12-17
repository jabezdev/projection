use std::path::Path;
use std::sync::{Arc, Mutex};

use network_server::live::{self, Certificate, Hub, Status};
use network_server::mdns;
use serde::Serialize;
use tauri::Manager;
use tokio::sync::watch;

use crate::settings::ConfigStore;

pub struct Senders {
    pub hub: Arc<Hub>,
    port: watch::Sender<Option<u16>>,
    status: Arc<Mutex<Status>>,
}

impl Senders {
    pub fn set_enabled(&self, enabled: bool) {
        self.hub.set_enabled(enabled);
        self.port.send_replace(enabled.then_some(live::DEFAULT_PORT));
    }
}

fn certificate(dir: &Path) -> anyhow::Result<Certificate> {
    let mut names = vec!["palto.local".to_string(), "localhost".to_string()];
    names.extend(mdns::lan_addresses().into_iter().map(|ip| ip.to_string()));
    Certificate::load_or_create(dir, names)
}

pub fn start(app: &tauri::App, dir: &Path, enabled: bool, shutdown: watch::Receiver<bool>) -> Arc<Senders> {
    let hub = Hub::new();
    hub.set_enabled(enabled);
    let (port, port_rx) = watch::channel(enabled.then_some(live::DEFAULT_PORT));
    let status = Arc::new(Mutex::new(Status::default()));
    let senders = Arc::new(Senders { hub: hub.clone(), port, status: status.clone() });
    app.manage(senders.clone());
    match certificate(dir) {
        Ok(identity) => {
            tauri::async_runtime::spawn(async move {
                if let Err(e) = live::run(hub, port_rx, identity, status, shutdown).await {
                    log::error!("Phone sender server failed: {e:#}");
                }
            });
        }
        Err(e) => {
            log::error!("Phone senders are unavailable: {e:#}");
            status.lock().expect("sender status poisoned").error = Some(format!("The secure certificate could not be made: {e}"));
        }
    }
    senders
}

#[derive(Serialize)]
pub struct SenderLink {
    slot: usize,
    name: Option<String>,
    screen: bool,
    url: String,
    qr_svg: Option<String>,
}

#[derive(Serialize)]
pub struct SendersInfo {
    enabled: bool,
    listening: bool,
    error: Option<String>,
    links: Vec<SenderLink>,
}

pub fn link(host: &str, slot: usize, key: &str) -> String {
    format!("https://{host}:{}/send?slot={slot}&key={key}", live::DEFAULT_PORT)
}

#[tauri::command]
pub fn get_senders(senders: tauri::State<'_, Arc<Senders>>) -> SendersInfo {
    let status = senders.status.lock().expect("sender status poisoned").clone();
    let enabled = senders.hub.enabled();
    let host = mdns::lan_addresses().first().map_or_else(|| "localhost".to_string(), |ip| ip.to_string());
    let links = senders
        .hub
        .senders()
        .into_iter()
        .map(|sender| {
            let url = link(&host, sender.slot, senders.hub.key());
            SenderLink { slot: sender.slot, name: sender.name, screen: sender.screen, qr_svg: enabled.then(|| network_server::qr_svg(&url)).flatten(), url }
        })
        .collect();
    SendersInfo { enabled, listening: status.listening.is_some(), error: status.error, links }
}

#[tauri::command]
pub fn set_senders_enabled(senders: tauri::State<'_, Arc<Senders>>, config: tauri::State<'_, ConfigStore>, enabled: bool) -> Result<(), String> {
    config.update(|c| c.senders_enabled = enabled)?;
    senders.set_enabled(enabled);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_link_carries_the_slot_and_key_over_https() {
        assert_eq!(link("192.168.1.20", 2, "abc"), "https://192.168.1.20:8443/send?slot=2&key=abc");
    }
}
