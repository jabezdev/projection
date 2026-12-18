use std::net::SocketAddr;
use std::sync::Arc;

use room::Room;
use serde::Deserialize;
use serde_json::json;
use tokio::net::TcpStream;

use super::live::Live;
use super::reply::{bad, client_id, done, json_body, refuse, send, Reply};
use super::sse::{self, Seat};
use crate::http::{respond, Request};
use crate::{now_ms, Shared};

const PAGE: &[u8] = include_bytes!("../../remote/room.html");

#[derive(Deserialize)]
struct Vote {
    client: String,
    poll: u64,
    choice: usize,
}

#[derive(Deserialize)]
struct Ask {
    client: String,
    #[serde(default)]
    name: String,
    text: String,
}

#[derive(Deserialize)]
struct Upvote {
    client: String,
    question: u64,
}

fn outcome(result: Result<(), String>) -> Reply {
    match result {
        Ok(()) => done(),
        Err(message) => bad(&message),
    }
}

async fn post(stream: &mut TcpStream, request: &Request, room: &Room, what: &str) -> anyhow::Result<Reply> {
    Ok(match what {
        "vote" => match json_body::<Vote>(stream, request).await? {
            Ok(v) => match client_id(&v.client) {
                Ok(client) => outcome(room.write(|s| s.audience.vote(&client, v.poll, v.choice))),
                Err(reply) => reply,
            },
            Err(reply) => reply,
        },
        "ask" => match json_body::<Ask>(stream, request).await? {
            Ok(a) => match client_id(&a.client) {
                Ok(client) => outcome(room.write(|s| s.audience.ask(&client, &a.name, &a.text, now_ms()))),
                Err(reply) => reply,
            },
            Err(reply) => reply,
        },
        "upvote" => match json_body::<Upvote>(stream, request).await? {
            Ok(u) => match client_id(&u.client) {
                Ok(client) => outcome(room.write(|s| s.audience.upvote(&client, u.question))),
                Err(reply) => reply,
            },
            Err(reply) => reply,
        },
        _ => refuse("404 Not Found", "Not found"),
    })
}

pub(super) async fn serve(mut stream: TcpStream, peer: SocketAddr, request: Request, shared: &Arc<Shared>, room: &Arc<Room>, what: &str) -> anyhow::Result<()> {
    let _ = peer;
    match (request.method.as_str(), what) {
        ("GET", "") => respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE).await,
        ("GET", "events") => {
            let Ok(client) = client_id(request.param("client").unwrap_or_default()) else {
                return send(&mut stream, bad("Reload this page")).await;
            };
            let Some(_seat) = Seat::take() else {
                return send(&mut stream, refuse("503 Service Unavailable", "The room is full. Try again in a minute.")).await;
            };
            let mut live = Live::of(&shared.host.snapshot());
            let church = shared.identity.name.clone();
            let watch = room.clone();
            sse::run(stream, room.subscribe(), shared.events.subscribe(), move |event| {
                if let Some(event) = event {
                    if !live.apply(event) {
                        return None;
                    }
                }
                Some(json!({ "church": church, "live": live.shown(), "audience": watch.read(|s| s.audience.for_client(&client)) }).to_string())
            })
            .await
        }
        ("POST", what) => {
            let reply = post(&mut stream, &request, room, what).await?;
            send(&mut stream, reply).await
        }
        _ => send(&mut stream, refuse("405 Method Not Allowed", "Not allowed")).await,
    }
}
