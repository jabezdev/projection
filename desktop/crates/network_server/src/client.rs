use std::net::SocketAddr;
use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};
use log::{info, warn};
use protocol::{EngineCommand, EngineEvent, Origin, Role};
use tokio::net::TcpStream;
use tokio::sync::broadcast;
use tokio_tungstenite::tungstenite::Message;

use crate::throttle::Throttle;
use crate::{api, feed, http, mdns, now_ms, Listen, Shared};

const COMMANDS_PER_SECOND: f64 = 15.0;
const COMMAND_BURST: f64 = 30.0;
const RECHECK: Duration = Duration::from_secs(2);

enum Client {
    Local,
    Device { id: String, name: String, role: Role },
}

impl Client {
    fn origin(&self) -> Origin {
        match self {
            Client::Local => Origin::local("local web page"),
            Client::Device { name, role, .. } => Origin::device(format!("phone {name}"), *role),
        }
    }
}

pub(crate) fn local_origin(origin: Option<&str>) -> bool {
    let Some(origin) = origin else { return true };
    let host = origin.split("://").nth(1).unwrap_or("").split('/').next().unwrap_or("");
    let host = host.rsplit_once(':').filter(|(h, port)| !h.is_empty() && port.chars().all(|c| c.is_ascii_digit())).map_or(host, |(h, _)| h);
    matches!(host, "localhost" | "127.0.0.1" | "[::1]") || host.eq_ignore_ascii_case(mdns::HOSTNAME)
}

#[allow(clippy::result_large_err)]
pub(crate) async fn refuse_websocket(stream: TcpStream, status: u16, message: &str) {
    use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
    let refuse = |_: &Request, _: Response| -> Result<Response, ErrorResponse> {
        let mut response = ErrorResponse::new(Some(message.to_string()));
        *response.status_mut() = tokio_tungstenite::tungstenite::http::StatusCode::from_u16(status).unwrap_or_default();
        Err(response)
    };
    let _ = tokio_tungstenite::accept_hdr_async(stream, refuse).await;
}

pub(crate) async fn handle(stream: TcpStream, peer: SocketAddr, shared: std::sync::Arc<Shared>) -> anyhow::Result<()> {
    let request = http::peek_request(&stream).await?;
    let local = peer.ip().is_loopback();
    let Listen { lan, feed, .. } = *shared.listen.borrow();
    if request.path == protocol::FEED_PATH && request.is_websocket() {
        if !local && !feed {
            refuse_websocket(stream, 403, "Lyrics sharing with OBS is off in PALTO").await;
            return Ok(());
        }
        return feed::serve(stream, peer, shared).await;
    }
    if !local && !lan && request.path != "/api/check" {
        return http::forbidden(stream).await;
    }
    if crate::room_http::wants(&request) {
        return crate::room_http::serve(stream, peer, request, &shared).await;
    }
    if request.path.starts_with(api::PREFIX) {
        return api::serve(stream, peer, request, &shared).await;
    }
    if !request.is_websocket() {
        if let Some(pages) = shared.pages.as_deref().filter(|_| crate::pages::wants(&request)) {
            let reply = pages.reply(&request.path, &request);
            return crate::pages::serve_reply(stream, reply).await;
        }
        return http::serve(stream, request, &shared.pairing, &shared.identity, now_ms).await;
    }
    let client = if local && local_origin(request.header("origin")) {
        Some(Client::Local)
    } else {
        request.param("token").and_then(|token| shared.pairing.authorize(token, now_ms())).map(|device| Client::Device { id: device.id, name: device.name, role: device.role })
    };
    let Some(client) = client else {
        refuse_websocket(stream, 401, "Pair this device first").await;
        warn!("Refused an unpaired remote connection from {peer}");
        return Ok(());
    };
    let remote = matches!(client, Client::Device { .. });
    if remote {
        shared.status.lock().expect("status poisoned").remote_clients += 1;
        info!("Remote device connected from {peer}");
    }
    let result = connection(tokio_tungstenite::accept_async(stream).await?, &client, &shared).await;
    if remote {
        shared.status.lock().expect("status poisoned").remote_clients -= 1;
        info!("Remote device at {peer} disconnected");
    }
    result
}

async fn connection(socket: tokio_tungstenite::WebSocketStream<TcpStream>, client: &Client, shared: &Shared) -> anyhow::Result<()> {
    let (mut sink, mut source) = socket.split();
    let mut events = shared.events.subscribe();
    let sync = || shared.host.snapshot().sync_events().to_vec();
    for event in sync() {
        sink.send(Message::Text(serde_json::to_string(&event)?.into())).await?;
    }
    let origin = client.origin();
    let mut throttle = Throttle::new(COMMANDS_PER_SECOND, COMMAND_BURST, Instant::now());
    let mut listen = shared.listen.clone();
    let mut recheck = tokio::time::interval(RECHECK);
    loop {
        tokio::select! {
            message = source.next() => {
                let Some(message) = message else { break };
                let message = message?;
                if !message.is_text() {
                    continue;
                }
                let refusal = if !throttle.allow(Instant::now()) {
                    Some("Too many commands at once; slow down".to_string())
                } else {
                    match serde_json::from_str::<EngineCommand>(message.to_text()?) {
                        Ok(command) => shared.host.command(command, &origin).err(),
                        Err(e) => Some(format!("Invalid command: {e}")),
                    }
                };
                if let Some(message) = refusal {
                    warn!("Refused WebSocket command: {message}");
                    let event = EngineEvent::Error { source: "remote".into(), message, recoverable: true };
                    sink.send(Message::Text(serde_json::to_string(&event)?.into())).await?;
                }
            }
            event = events.recv() => {
                match event {
                    Ok(event) => {
                        if sink.send(Message::Text(serde_json::to_string(&event)?.into())).await.is_err() {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(skipped)) => {
                        warn!("WebSocket client lagged by {skipped} events; resynchronizing");
                        for event in sync() {
                            sink.send(Message::Text(serde_json::to_string(&event)?.into())).await?;
                        }
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
            changed = listen.changed(), if matches!(client, Client::Device { .. }) => {
                if changed.is_err() || !listen.borrow().lan {
                    break;
                }
            }
            _ = recheck.tick(), if matches!(client, Client::Device { .. }) => {
                if let Client::Device { id, .. } = client {
                    if !shared.pairing.is_paired(id) {
                        break;
                    }
                }
            }
        }
    }
    let _ = sink.close().await;
    Ok(())
}
