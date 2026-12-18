use std::sync::Arc;

use room::Room;
use serde_json::json;
use tokio::net::TcpStream;

use super::reply::{done, ok, refuse, send};
use super::upload;
use crate::http::{respond, Request};
use crate::{now_ms, Shared};

const PAGE: &[u8] = include_bytes!("../../remote/guest.html");

fn who(request: &Request) -> String {
    let given = crate::api::percent_decode(request.param("who").unwrap_or_default());
    given.chars().filter(|c| !c.is_control()).take(40).collect::<String>().trim().to_string()
}

pub(super) async fn serve(mut stream: TcpStream, request: Request, shared: &Arc<Shared>, room: &Arc<Room>, token: &str, what: &str) -> anyhow::Result<()> {
    let Some(guest) = room.guest_open(token, now_ms()) else {
        shared.guard.failed(peer_of(&stream), std::time::Instant::now());
        return respond(&mut stream, "404 Not Found", "text/plain; charset=utf-8", b"This upload link is not open any more. Ask the person who sent it for a new one.").await;
    };
    match (request.method.as_str(), what) {
        ("GET", "") => respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE).await,
        ("GET", "info") => send(&mut stream, ok(json!({ "label": guest.label, "left": guest.max_files - guest.used, "church": shared.identity.name }))).await,
        ("POST", "upload") => {
            let name = who(&request);
            let from = if name.is_empty() { format!("Guest: {}", guest.label) } else { format!("Guest: {} ({name})", guest.label) };
            match upload::receive(&mut stream, &request, room, &from, true).await? {
                Ok(_) => {
                    let _ = room.configure(|saved| {
                        if let Some(g) = saved.guests.iter_mut().find(|g| g.token == token) {
                            g.used += 1;
                        }
                    });
                    send(&mut stream, done()).await
                }
                Err(reply) => send(&mut stream, reply).await,
            }
        }
        _ => send(&mut stream, refuse("405 Method Not Allowed", "Not allowed")).await,
    }
}

fn peer_of(stream: &TcpStream) -> std::net::IpAddr {
    stream.peer_addr().map_or(std::net::IpAddr::from([0, 0, 0, 0]), |a| a.ip())
}
