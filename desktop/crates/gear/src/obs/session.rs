use std::collections::HashMap;

use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use tokio::sync::{mpsc, watch};
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;

use super::auth;
use super::message::{self, Event, Incoming};
use super::status::{scene_names, ObsCommand, ObsStatus};
use crate::link::{Health, CONNECT_TIMEOUT, REPLY_TIMEOUT};

enum Pending {
    Scenes,
    Stream,
    Record,
    Command(ObsCommand),
}

pub struct Target {
    pub url: String,
    pub password: String,
}

type Socket = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

async fn read_text(socket: &mut Socket) -> Result<Option<String>, String> {
    match socket.next().await {
        Some(Ok(Message::Text(text))) => Ok(Some(text.as_str().to_string())),
        Some(Ok(Message::Close(_))) | None => Err("OBS closed the connection. If it has a password, check it here.".into()),
        Some(Ok(_)) => Ok(None),
        Some(Err(e)) => Err(format!("The connection to OBS broke ({e}).")),
    }
}

async fn handshake(socket: &mut Socket, password: &str) -> Result<(), String> {
    let hello = loop {
        match timeout(REPLY_TIMEOUT, read_text(socket)).await.map_err(|_| "OBS did not answer. Is the WebSocket server on in OBS (Tools, WebSocket Server Settings)?".to_string())?? {
            Some(text) => break message::parse(&text),
            None => continue,
        }
    };
    let Incoming::Hello { challenge } = hello else { return Err("That address is not an OBS WebSocket server.".into()) };
    let answer = match challenge {
        Some(_) if password.is_empty() => return Err("OBS asks for a password. Enter it here.".into()),
        Some((challenge, salt)) => Some(auth::answer(password, &salt, &challenge)),
        None => None,
    };
    socket.send(Message::text(message::identify(answer))).await.map_err(|e| e.to_string())?;
    loop {
        match timeout(REPLY_TIMEOUT, read_text(socket)).await.map_err(|_| "OBS did not accept the connection.".to_string())?? {
            Some(text) if message::parse(&text) == Incoming::Identified => return Ok(()),
            _ => {}
        }
    }
}

struct Requests {
    next: u64,
    pending: HashMap<String, Pending>,
}

impl Requests {
    fn send(&mut self, kind: &str, data: Value, what: Pending) -> (String, Message) {
        self.next += 1;
        let id = self.next.to_string();
        self.pending.insert(id.clone(), what);
        (id.clone(), Message::text(message::request(kind, &id, data)))
    }
}

fn apply(status: &mut ObsStatus, incoming: Incoming, requests: &mut Requests) -> bool {
    match incoming {
        Incoming::Event(Event::Scene(name)) => status.scene = Some(name),
        Incoming::Event(Event::Stream(on)) => status.streaming = on,
        Incoming::Event(Event::Record(on)) => status.recording = on,
        Incoming::Event(Event::SceneList) => return true,
        Incoming::Response { id, ok, comment, data } => match requests.pending.remove(&id) {
            Some(Pending::Scenes) if ok => {
                status.scenes = scene_names(&data);
                status.scene = data["currentProgramSceneName"].as_str().map(str::to_string);
            }
            Some(Pending::Stream) if ok => status.streaming = data["outputActive"].as_bool().unwrap_or(false),
            Some(Pending::Record) if ok => status.recording = data["outputActive"].as_bool().unwrap_or(false),
            Some(Pending::Command(command)) => status.problem = (!ok).then(|| format!("OBS could not {}: {}", command.describe(), comment)),
            _ => {}
        },
        _ => {}
    }
    false
}

pub async fn run(target: &Target, commands: &mut mpsc::Receiver<ObsCommand>, status: &watch::Sender<ObsStatus>) -> Result<(), String> {
    let (mut socket, _) = timeout(CONNECT_TIMEOUT, tokio_tungstenite::connect_async(target.url.as_str()))
        .await
        .map_err(|_| "Cannot reach OBS. Check the address, and that OBS is open.".to_string())?
        .map_err(|_| "Cannot reach OBS. Check the address, and that OBS is open.".to_string())?;
    handshake(&mut socket, &target.password).await?;
    while commands.try_recv().is_ok() {}
    let mut requests = Requests { next: 0, pending: HashMap::new() };
    status.send_modify(|s| *s = ObsStatus { health: Health::connected("Connected to OBS."), ..ObsStatus::default() });
    for (kind, what) in [("GetSceneList", Pending::Scenes), ("GetStreamStatus", Pending::Stream), ("GetRecordStatus", Pending::Record)] {
        let (_, frame) = requests.send(kind, Value::Null, what);
        socket.send(frame).await.map_err(|e| e.to_string())?;
    }
    loop {
        tokio::select! {
            received = socket.next() => match received {
                Some(Ok(Message::Text(text))) => {
                    let mut refresh = false;
                    status.send_modify(|s| refresh = apply(s, message::parse(text.as_str()), &mut requests));
                    if refresh {
                        let (_, frame) = requests.send("GetSceneList", Value::Null, Pending::Scenes);
                        socket.send(frame).await.map_err(|e| e.to_string())?;
                    }
                }
                Some(Ok(Message::Ping(payload))) => socket.send(Message::Pong(payload)).await.map_err(|e| e.to_string())?,
                Some(Ok(_)) => {}
                Some(Err(e)) => return Err(format!("The connection to OBS broke ({e}).")),
                None => return Err("OBS closed the connection.".into()),
            },
            command = commands.recv() => {
                let Some(command) = command else { return Ok(()) };
                let (kind, data) = command.request();
                let (_, frame) = requests.send(kind, data, Pending::Command(command));
                socket.send(frame).await.map_err(|e| e.to_string())?;
            }
        }
    }
}
