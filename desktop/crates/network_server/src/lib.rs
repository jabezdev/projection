mod client;
mod feed;
pub mod http;
pub mod mdns;
pub mod osc;
pub mod pairing;
pub mod signage;
mod throttle;

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use log::{error, info, warn};
use protocol::{EngineCommand, EngineEvent, EngineSnapshot};
use tokio::net::TcpListener;
use tokio::sync::{broadcast, watch};

use pairing::Pairing;

pub type CommandSink = Arc<dyn Fn(EngineCommand) -> Result<(), String> + Send + Sync>;
pub type SnapshotProvider = Arc<dyn Fn() -> EngineSnapshot + Send + Sync>;
pub type SignageProvider = Arc<dyn Fn() -> signage::SignagePayload + Send + Sync>;

const REBIND: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Listen {
    pub lan: bool,
    pub feed: bool,
    pub signage: bool,
    pub port: u16,
}

impl Listen {
    pub fn addr(&self) -> SocketAddr {
        let ip = if self.lan || self.feed || self.signage { IpAddr::V4(Ipv4Addr::UNSPECIFIED) } else { IpAddr::V4(Ipv4Addr::LOCALHOST) };
        SocketAddr::new(ip, self.port)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ServerStatus {
    pub listening: Option<SocketAddr>,
    pub error: Option<String>,
    pub remote_clients: usize,
    pub feed_clients: Vec<SocketAddr>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Identity {
    pub name: String,
    pub version: String,
}

pub struct RemoteServer {
    listen: watch::Receiver<Listen>,
    commands: CommandSink,
    events: broadcast::Sender<EngineEvent>,
    snapshot: SnapshotProvider,
    signage: SignageProvider,
    pairing: Arc<Pairing>,
    identity: Identity,
    status: Arc<Mutex<ServerStatus>>,
    shutdown: watch::Receiver<bool>,
}

struct Shared {
    commands: CommandSink,
    events: broadcast::Sender<EngineEvent>,
    snapshot: SnapshotProvider,
    signage: SignageProvider,
    pairing: Arc<Pairing>,
    identity: Identity,
    status: Arc<Mutex<ServerStatus>>,
    listen: watch::Receiver<Listen>,
}

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

impl RemoteServer {
    pub fn new(
        listen: watch::Receiver<Listen>,
        commands: CommandSink,
        events: broadcast::Sender<EngineEvent>,
        snapshot: SnapshotProvider,
        pairing: Arc<Pairing>,
        identity: Identity,
        shutdown: watch::Receiver<bool>,
    ) -> Self {
        Self {
            listen,
            commands,
            events,
            snapshot,
            signage: Arc::new(signage::SignagePayload::default),
            pairing,
            identity,
            status: Arc::default(),
            shutdown,
        }
    }

    pub fn with_signage(mut self, provider: SignageProvider) -> Self {
        self.signage = provider;
        self
    }

    pub fn status(&self) -> Arc<Mutex<ServerStatus>> {
        self.status.clone()
    }

    pub async fn run(self) -> anyhow::Result<()> {
        let shared = Arc::new(Shared {
            commands: self.commands,
            events: self.events,
            snapshot: self.snapshot,
            signage: self.signage,
            pairing: self.pairing,
            identity: self.identity,
            status: self.status,
            listen: self.listen.clone(),
        });
        let mut listen = self.listen;
        let mut shutdown = self.shutdown;
        loop {
            let target = *listen.borrow_and_update();
            let listener = match TcpListener::bind(target.addr()).await {
                Ok(listener) => {
                    info!("Remote server listening on {}", target.addr());
                    let mut status = shared.status.lock().expect("status poisoned");
                    status.listening = Some(target.addr());
                    status.error = None;
                    Some(listener)
                }
                Err(e) => {
                    error!("Network server failed: cannot listen on {}: {e}", target.addr());
                    let mut status = shared.status.lock().expect("status poisoned");
                    status.listening = None;
                    status.error = Some(format!("Port {} is not available ({e}). Choose another port.", target.port));
                    None
                }
            };
            loop {
                tokio::select! {
                    _ = shutdown.changed() => return Ok(()),
                    changed = listen.changed() => {
                        if changed.is_err() {
                            return Ok(());
                        }
                        if *listen.borrow() != target {
                            break;
                        }
                    }
                    _ = tokio::time::sleep(REBIND), if listener.is_none() => break,
                    accepted = async { listener.as_ref().expect("guarded").accept().await }, if listener.is_some() => {
                        match accepted {
                            Ok((stream, peer)) => {
                                let shared = shared.clone();
                                tokio::spawn(async move {
                                    if let Err(e) = client::handle(stream, peer, shared).await {
                                        log::debug!("Remote connection from {peer}: {e:#}");
                                    }
                                });
                            }
                            Err(e) => warn!("Accepting a remote connection: {e}"),
                        }
                    }
                }
            }
        }
    }
}


pub fn qr_svg(text: &str) -> Option<String> {
    let code = qrcode::QrCode::new(text.as_bytes()).ok()?;
    Some(code.render::<qrcode::render::svg::Color>().min_dimensions(200, 200).quiet_zone(true).build())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::local_origin;

    #[test]
    fn only_pages_from_this_computer_count_as_local() {
        assert!(local_origin(None), "programs send no origin");
        assert!(local_origin(Some("http://127.0.0.1:8080")));
        assert!(local_origin(Some("http://localhost:5174")));
        assert!(local_origin(Some("http://palto.local:8080")));
        assert!(!local_origin(Some("https://example.com")));
        assert!(!local_origin(Some("http://127.0.0.1.evil.example")));
        assert!(!local_origin(Some("null")));
    }

    #[test]
    fn a_qr_code_renders_as_svg() {
        assert!(qr_svg("http://192.168.1.20:8080/").unwrap().starts_with("<?xml"));
    }
}
