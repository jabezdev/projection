use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;

use protocol::Role;
use room::Room;
use serde::Deserialize;
use serde_json::json;
use tokio::net::TcpStream;

use super::reply::{bad, done, json_body, refuse, send};
use super::sse::{self, Seat};
use super::upload;
use crate::http::Request;
use crate::{now_ms, Shared};

#[derive(Deserialize)]
struct Say {
    text: String,
}

#[derive(Deserialize)]
struct Seen {
    upto: u64,
}

fn token_of(request: &Request) -> Option<&str> {
    let bearer = request.header("authorization").and_then(|value| value.strip_prefix("Bearer ").or_else(|| value.strip_prefix("bearer ")));
    bearer.map(str::trim).or_else(|| request.param("token"))
}

pub(super) async fn serve(mut stream: TcpStream, peer: SocketAddr, request: Request, shared: &Arc<Shared>, room: &Arc<Room>, what: &str) -> anyhow::Result<()> {
    let Some(device) = token_of(&request).and_then(|token| shared.pairing.authorize(token, now_ms())) else {
        shared.guard.failed(peer.ip(), Instant::now());
        return send(&mut stream, refuse("401 Unauthorized", "Pair this phone first")).await;
    };
    match (request.method.as_str(), what) {
        ("GET", "events") => {
            let Some(_seat) = Seat::take() else {
                return send(&mut stream, refuse("503 Service Unavailable", "Too many phones are connected")).await;
            };
            let watch = room.clone();
            let id = device.id.clone();
            let name = device.name.clone();
            let role = device.role;
            sse::run(stream, room.subscribe(), shared.events.subscribe(), move |event| {
                if event.is_some() {
                    return None;
                }
                Some(json!({ "me": name, "role": role, "can_upload": role != Role::Viewer, "messages": watch.read(|s| s.chat.for_device(&id)) }).to_string())
            })
            .await
        }
        ("POST", "chat") => {
            let reply = match json_body::<Say>(&mut stream, &request).await? {
                Ok(say) => match room.write(|s| s.chat.from_device(&device.id, &device.name, &say.text, now_ms())) {
                    Ok(_) => done(),
                    Err(message) => bad(&message),
                },
                Err(reply) => reply,
            };
            send(&mut stream, reply).await
        }
        ("POST", "seen") => {
            let reply = match json_body::<Seen>(&mut stream, &request).await? {
                Ok(seen) => {
                    room.write(|s| s.chat.mark_seen(&device.id, seen.upto));
                    done()
                }
                Err(reply) => reply,
            };
            send(&mut stream, reply).await
        }
        ("POST", "upload") => {
            if device.role == Role::Viewer {
                return send(&mut stream, refuse("403 Forbidden", "This phone can only watch. Ask the operator to pair it as a presenter to send files.")).await;
            }
            match upload::receive(&mut stream, &request, room, &device.name, false).await? {
                Ok(_) => send(&mut stream, done()).await,
                Err(reply) => send(&mut stream, reply).await,
            }
        }
        _ => send(&mut stream, refuse("404 Not Found", "Not found")).await,
    }
}
