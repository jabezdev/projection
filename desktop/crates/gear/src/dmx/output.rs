use std::net::SocketAddr;
use std::time::{Duration, Instant};

use tokio::net::UdpSocket;
use tokio::sync::{mpsc, watch};

use super::packets::{self, ARTNET_PORT, SACN_PORT};
use super::settings::{blend, DmxSettings, Protocol, CHANNELS};
use crate::link::Health;

const FADE_STEP: Duration = Duration::from_millis(33);
const REFRESH: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DmxCommand {
    Scene(String),
    Blackout,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize)]
pub struct DmxStatus {
    pub health: Health,
    pub scene: Option<String>,
    pub problem: Option<String>,
}

pub fn destination(settings: &DmxSettings) -> Result<SocketAddr, String> {
    let host = settings.host.trim();
    let (default, port) = match settings.protocol {
        Protocol::ArtNet => ("255.255.255.255".to_string(), ARTNET_PORT),
        Protocol::Sacn => (packets::sacn_multicast(settings.universe), SACN_PORT),
    };
    let host = if host.is_empty() { default } else { host.to_string() };
    format!("{host}:{port}").parse().map_err(|_| format!("{host} is not an IP address (for example 192.168.1.50)."))
}

fn cid() -> [u8; 16] {
    let mut bytes = *b"PALTO-lighting-0";
    let tail = std::process::id().to_be_bytes();
    bytes[12..].copy_from_slice(&tail);
    bytes
}

struct Fade {
    from: [u8; CHANNELS],
    to: [u8; CHANNELS],
    started: Instant,
    length: Duration,
}

pub async fn run(settings: DmxSettings, target: SocketAddr, mut commands: mpsc::Receiver<DmxCommand>, status: watch::Sender<DmxStatus>) {
    let socket = match UdpSocket::bind("0.0.0.0:0").await {
        Ok(socket) => socket,
        Err(e) => {
            status.send_modify(|s| s.health = Health::failed(format!("Cannot send lighting data ({e}).")));
            return;
        }
    };
    if target.ip().is_multicast() || matches!(settings.protocol, Protocol::ArtNet) {
        let _ = socket.set_broadcast(true);
    }
    status.send_modify(|s| s.health = Health::connected(format!("Sending {} to {target}.", if settings.protocol == Protocol::Sacn { "sACN" } else { "Art-Net" })));
    let id = cid();
    let mut frame = [0u8; CHANNELS];
    let mut fade: Option<Fade> = None;
    let mut sequence = 0u8;
    loop {
        let wait = if fade.is_some() { FADE_STEP } else { REFRESH };
        tokio::select! {
            command = commands.recv() => {
                let Some(command) = command else { return };
                let (name, to, length) = match &command {
                    DmxCommand::Blackout => (None, [0u8; CHANNELS], Duration::ZERO),
                    DmxCommand::Scene(name) => match settings.scenes.iter().find(|scene| &scene.name == name) {
                        Some(scene) => (Some(name.clone()), scene.frame(), Duration::from_millis(u64::from(scene.fade_ms))),
                        None => {
                            status.send_modify(|s| s.problem = Some(format!("There is no lighting scene called {name}.")));
                            continue;
                        }
                    },
                };
                status.send_modify(|s| {
                    s.scene = name;
                    s.problem = None;
                });
                if length.is_zero() {
                    frame = to;
                    fade = None;
                } else {
                    fade = Some(Fade { from: frame, to, started: Instant::now(), length });
                }
            }
            _ = tokio::time::sleep(wait) => {}
        }
        if let Some(active) = &fade {
            let progress = active.started.elapsed().as_secs_f32() / active.length.as_secs_f32();
            frame = blend(&active.from, &active.to, progress);
            if progress >= 1.0 {
                fade = None;
            }
        }
        sequence = sequence.wrapping_add(1).max(1);
        let packet = match settings.protocol {
            Protocol::ArtNet => packets::artnet(settings.universe, sequence, &frame),
            Protocol::Sacn => packets::sacn(settings.universe, sequence, &id, "PALTO", &frame),
        };
        if let Err(e) = socket.send_to(&packet, target).await {
            log::debug!("Lighting: {e}");
        }
    }
}
