use std::sync::Arc;
use std::time::{Duration, Instant};

use network_server::pairing::Pairing;
use network_server::{Host, Identity, Listen, RemoteServer};
use protocol::{Action, EngineCommand, EngineEvent, EngineSnapshot, Origin, ProgramState, Role};
use room::{Guest, Room};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::{broadcast, watch};

struct Quiet;

impl Host for Quiet {
    fn snapshot(&self) -> EngineSnapshot {
        EngineSnapshot::default()
    }

    fn command(&self, _: EngineCommand, _: &Origin) -> Result<(), String> {
        Ok(())
    }

    fn act(&self, _: Action, _: &Origin) -> Result<bool, String> {
        Ok(true)
    }

    fn log(&self, _: usize) -> serde_json::Value {
        serde_json::Value::Null
    }
}

struct Running {
    port: u16,
    room: Arc<Room>,
    pairing: Arc<Pairing>,
    events: broadcast::Sender<EngineEvent>,
    _dir: tempfile::TempDir,
    _keep: (watch::Sender<Listen>, watch::Sender<bool>),
}

async fn start() -> Running {
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let (listen, listen_rx) = watch::channel(Listen { lan: false, feed: false, port });
    let (events, _) = broadcast::channel(16);
    let (shutdown, shutdown_rx) = watch::channel(false);
    let pairing = Arc::new(Pairing::in_memory());
    let dir = tempfile::tempdir().unwrap();
    let room = Arc::new(Room::load(dir.path()));
    let identity = Identity { name: "Church PC".into(), version: "0.0.0".into() };
    let server = RemoteServer::new(listen_rx, Arc::new(Quiet), events.clone(), pairing.clone(), identity, shutdown_rx).with_room(room.clone());
    tokio::spawn(server.run());
    tokio::time::sleep(Duration::from_millis(200)).await;
    Running { port, room, pairing, events, _dir: dir, _keep: (listen, shutdown) }
}

async fn call(port: u16, method: &str, target: &str, body: &[u8]) -> (u16, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let head = format!("{method} {target} HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n", body.len());
    stream.write_all(head.as_bytes()).await.unwrap();
    stream.write_all(body).await.unwrap();
    let mut bytes = Vec::new();
    stream.read_to_end(&mut bytes).await.unwrap();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let status = text.split(' ').nth(1).unwrap_or("0").parse().unwrap();
    (status, text.split("\r\n\r\n").nth(1).unwrap_or("").to_string())
}

async fn json(port: u16, target: &str, body: serde_json::Value) -> (u16, serde_json::Value) {
    let (status, text) = call(port, "POST", target, body.to_string().as_bytes()).await;
    (status, serde_json::from_str(&text).unwrap_or_default())
}

async fn first_message(port: u16, target: &str) -> serde_json::Value {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    stream.write_all(format!("GET {target} HTTP/1.1\r\nHost: x\r\n\r\n").as_bytes()).await.unwrap();
    let mut seen = String::new();
    let mut chunk = [0u8; 4096];
    while !seen.contains("\n\n") || !seen.contains("data: ") {
        let n = tokio::time::timeout(Duration::from_secs(5), stream.read(&mut chunk)).await.expect("the stream answers").unwrap();
        assert!(n > 0, "the stream stays open");
        seen.push_str(&String::from_utf8_lossy(&chunk[..n]));
    }
    let data = seen.split("data: ").nth(1).unwrap().split("\n\n").next().unwrap();
    serde_json::from_str(data).unwrap()
}

fn pair(running: &Running, role: Role, name: &str) -> String {
    let code = running.pairing.start(Instant::now(), role);
    running.pairing.pair(&code, name, Instant::now(), 0).unwrap()
}

const CLIENT: &str = "0123456789abcdef";

#[tokio::test]
async fn the_congregation_link_is_closed_until_it_is_turned_on_and_needs_its_key() {
    let running = start().await;
    let key = running.room.read(|s| s.saved.key.clone());
    assert_eq!(call(running.port, "GET", &format!("/room/{key}"), b"").await.0, 404);
    running.room.configure(|s| s.congregation = true).unwrap();
    let (status, page) = call(running.port, "GET", &format!("/room/{key}"), b"").await;
    assert_eq!(status, 200);
    assert!(page.contains("<title>Service words</title>"));
    assert_eq!(call(running.port, "GET", "/room/wrongkey", b"").await.0, 404);
}

#[tokio::test]
async fn a_phone_in_the_pews_follows_the_words_and_votes() {
    let running = start().await;
    let key = running.room.read(|s| s.saved.key.clone());
    running.room.configure(|s| s.congregation = true).unwrap();
    running.room.write(|s| s.audience.start_poll("Ready?", &["Yes".into(), "No".into()])).unwrap();
    let first = first_message(running.port, &format!("/room/{key}/events?client={CLIENT}")).await;
    assert_eq!(first["church"], "Church PC");
    assert_eq!(first["audience"]["poll"]["question"], "Ready?");
    assert!(first["audience"]["poll"]["counts"].is_null(), "results wait for a vote");
    let poll = first["audience"]["poll"]["id"].as_u64().unwrap();

    let (status, _) = json(running.port, &format!("/room/{key}/vote"), serde_json::json!({ "client": CLIENT, "poll": poll, "choice": 0 })).await;
    assert_eq!(status, 200);
    let after = first_message(running.port, &format!("/room/{key}/events?client={CLIENT}")).await;
    assert_eq!(after["audience"]["poll"]["counts"], serde_json::json!([1, 0]));
    let (status, answer) = json(running.port, &format!("/room/{key}/vote"), serde_json::json!({ "client": "x", "poll": poll, "choice": 0 })).await;
    assert_eq!((status, answer["error"].as_str().is_some()), (400, true), "a page without an identity is refused");
}

#[tokio::test]
async fn the_words_arrive_when_the_engine_changes() {
    let running = start().await;
    let key = running.room.read(|s| s.saved.key.clone());
    running.room.configure(|s| s.congregation = true).unwrap();
    let mut stream = TcpStream::connect(("127.0.0.1", running.port)).await.unwrap();
    stream.write_all(format!("GET /room/{key}/events?client={CLIENT} HTTP/1.1\r\nHost: x\r\n\r\n").as_bytes()).await.unwrap();
    let mut seen = String::new();
    let mut chunk = [0u8; 4096];
    let event = EngineEvent::ProgramChanged { program_state: ProgramState { active_text: "Amazing grace".into(), ..ProgramState::default() }, version: 1 };
    let deadline = Instant::now() + Duration::from_secs(5);
    while !seen.contains("Amazing grace") {
        assert!(Instant::now() < deadline, "the words never arrived: {seen}");
        let _ = running.events.send(event.clone());
        if let Ok(Ok(n)) = tokio::time::timeout(Duration::from_millis(300), stream.read(&mut chunk)).await {
            seen.push_str(&String::from_utf8_lossy(&chunk[..n]));
        }
    }
}

#[tokio::test]
async fn questions_wait_for_the_operator() {
    let running = start().await;
    let key = running.room.read(|s| s.saved.key.clone());
    running.room.configure(|s| s.congregation = true).unwrap();
    let (status, _) = json(running.port, &format!("/room/{key}/ask"), serde_json::json!({ "client": CLIENT, "name": "Ann", "text": "Why?" })).await;
    assert_eq!(status, 400, "closed until the operator opens questions");
    running.room.write(|s| s.audience.set_qa_open(true));
    let (status, _) = json(running.port, &format!("/room/{key}/ask"), serde_json::json!({ "client": CLIENT, "name": "Ann", "text": "Why?" })).await;
    assert_eq!(status, 200);
    assert_eq!(running.room.summary().questions, 1);
}

#[tokio::test]
async fn a_paired_phone_chats_with_the_operator() {
    let running = start().await;
    let token = pair(&running, Role::Presenter, "Choir phone");
    let (status, _) = json(running.port, "/api/v1/room/chat?token=nope", serde_json::json!({ "text": "hi" })).await;
    assert_eq!(status, 401);
    let (status, _) = json(running.port, &format!("/api/v1/room/chat?token={token}"), serde_json::json!({ "text": "Mic issue" })).await;
    assert_eq!(status, 200);
    let summary = running.room.summary();
    assert_eq!((summary.unread, summary.last_message), (1, Some(("Choir phone".into(), "Mic issue".into()))));
    running.room.write(|s| s.chat.from_operator(None, "On it", 5)).unwrap();
    let first = first_message(running.port, &format!("/api/v1/room/events?token={token}")).await;
    assert_eq!(first["me"], "Choir phone");
    assert_eq!(first["messages"].as_array().unwrap().len(), 2);
    let (status, _) = json(running.port, &format!("/api/v1/room/seen?token={token}"), serde_json::json!({ "upto": 2 })).await;
    assert_eq!(status, 200);
    assert!(running.room.read(|s| s.chat.all().last().unwrap().seen));
}

#[tokio::test]
async fn a_presenter_phone_uploads_and_a_viewer_phone_cannot() {
    let running = start().await;
    let presenter = pair(&running, Role::Presenter, "Preacher");
    let viewer = pair(&running, Role::Viewer, "Watcher");
    let picture = b"\x89PNG\r\n\x1a\nnot really a picture".to_vec();
    let (status, _) = call(running.port, "POST", &format!("/api/v1/room/upload?token={presenter}&name=Slide%201.png"), &picture).await;
    assert_eq!(status, 200);
    let waiting = running.room.read(|s| s.inbox.list());
    assert_eq!((waiting.len(), waiting[0].name.as_str(), waiting[0].from.as_str(), waiting[0].size), (1, "Slide 1.png", "Preacher", picture.len() as u64));
    assert_eq!(std::fs::read(&waiting[0].path).unwrap(), picture);
    let (status, _) = call(running.port, "POST", &format!("/api/v1/room/upload?token={viewer}&name=a.png"), &picture).await;
    assert_eq!(status, 403);
    let (status, _) = call(running.port, "POST", &format!("/api/v1/room/upload?token={presenter}&name=run.exe"), b"MZ").await;
    assert_eq!(status, 413);
    let (status, _) = call(running.port, "POST", &format!("/api/v1/room/upload?token={presenter}&name=fake.pdf"), b"MZ not a pdf").await;
    assert_eq!(status, 400);
    assert_eq!(running.room.summary().uploads, 1);
}

#[tokio::test]
async fn a_guest_link_takes_a_few_files_without_an_account_and_then_closes() {
    let running = start().await;
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
    running.room.configure(|s| s.guests.push(Guest::new("g1".into(), "guesttoken".into(), "Pastor Lee", 2, 1, now))).unwrap();
    let (status, page) = call(running.port, "GET", "/guest/guesttoken", b"").await;
    assert_eq!(status, 200);
    assert!(page.contains("Send to the service"));
    let (status, info) = json_get(running.port, "/guest/guesttoken/info").await;
    assert_eq!((status, info["label"].as_str(), info["left"].as_u64()), (200, Some("Pastor Lee"), Some(1)));
    let (status, _) = call(running.port, "POST", "/guest/guesttoken/upload?name=talk.pdf&who=Lee", b"%PDF-1.4 a talk").await;
    assert_eq!(status, 200);
    let waiting = running.room.read(|s| s.inbox.list());
    assert_eq!((waiting[0].from.as_str(), waiting[0].guest), ("Guest: Pastor Lee (Lee)", true));
    let (status, _) = call(running.port, "POST", "/guest/guesttoken/upload?name=talk2.pdf", b"%PDF-1.4 more").await;
    assert_eq!(status, 404, "the link ran out");
    assert_eq!(call(running.port, "GET", "/guest/wrong", b"").await.0, 404);
}

async fn json_get(port: u16, target: &str) -> (u16, serde_json::Value) {
    let (status, text) = call(port, "GET", target, b"").await;
    (status, serde_json::from_str(&text).unwrap_or_default())
}
