use std::sync::{Arc, Mutex};
use std::time::Duration;

use network_server::pairing::Pairing;
use network_server::{Host, Identity, Listen, RemoteServer};
use protocol::{Action, EngineCommand, EngineSnapshot, Origin, Role};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::{broadcast, watch};

#[derive(Default)]
struct Recorder {
    acted: Mutex<Vec<(Action, String)>>,
}

impl Host for Recorder {
    fn snapshot(&self) -> EngineSnapshot {
        EngineSnapshot::default()
    }

    fn command(&self, _: EngineCommand, _: &Origin) -> Result<(), String> {
        Ok(())
    }

    fn act(&self, action: Action, origin: &Origin) -> Result<bool, String> {
        self.acted.lock().unwrap().push((action, origin.source.clone()));
        Ok(true)
    }

    fn log(&self, limit: usize) -> serde_json::Value {
        serde_json::json!({ "limit": limit })
    }
}

struct Running {
    port: u16,
    host: Arc<Recorder>,
    pairing: Arc<Pairing>,
    _keep: (watch::Sender<Listen>, watch::Sender<bool>),
}

async fn start() -> Running {
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let (listen, listen_rx) = watch::channel(Listen { lan: false, feed: false, port });
    let (events, _) = broadcast::channel(16);
    let (shutdown, shutdown_rx) = watch::channel(false);
    let pairing = Arc::new(Pairing::in_memory());
    let host = Arc::new(Recorder::default());
    let identity = Identity { name: "Church PC".into(), version: "0.0.0".into() };
    let server = RemoteServer::new(listen_rx, host.clone(), events, pairing.clone(), identity, shutdown_rx);
    tokio::spawn(server.run());
    tokio::time::sleep(Duration::from_millis(200)).await;
    Running { port, host, pairing, _keep: (listen, shutdown) }
}

async fn call(port: u16, method: &str, target: &str, headers: &[(&str, &str)], body: &str) -> (u16, serde_json::Value) {
    let mut stream = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let extra: String = headers.iter().map(|(n, v)| format!("{n}: {v}\r\n")).collect();
    let request = format!("{method} {target} HTTP/1.1\r\nHost: x\r\n{extra}Content-Length: {}\r\n\r\n{body}", body.len());
    stream.write_all(request.as_bytes()).await.unwrap();
    let mut text = String::new();
    stream.read_to_string(&mut text).await.unwrap();
    let status = text.split(' ').nth(1).unwrap_or_else(|| panic!("empty reply: {text:?}")).parse().unwrap();
    let json = serde_json::from_str(text.split("\r\n\r\n").nth(1).unwrap_or("null")).unwrap_or(serde_json::Value::Null);
    (status, json)
}

const JSON: (&str, &str) = ("Content-Type", "application/json");

#[tokio::test]
async fn a_program_on_this_computer_sets_state_and_reads_it_back() {
    let server = start().await;
    let (status, body) = call(server.port, "POST", "/api/v1/actions", &[JSON], r#"{"action":"black","on":true}"#).await;
    assert_eq!((status, body["ok"].as_bool(), body["changed"].as_bool()), (200, Some(true), Some(true)));
    let (status, _) = call(server.port, "POST", "/api/v1/actions/timer_start", &[JSON], r#"{"seconds":90}"#).await;
    assert_eq!(status, 200);
    let acted = server.host.acted.lock().unwrap().clone();
    assert_eq!(acted[0], (Action::Black { on: Some(true) }, "REST".to_string()));
    assert_eq!(acted[1].0, Action::TimerStart { seconds: 90 });
    let (status, state) = call(server.port, "GET", "/api/v1/state", &[], "").await;
    assert_eq!((status, state["black"].as_bool()), (200, Some(false)));
    let (_, actions) = call(server.port, "GET", "/api/v1/actions", &[], "").await;
    assert!(actions.as_array().unwrap().iter().any(|a| a["id"] == "next"));
}

#[tokio::test]
async fn bad_requests_get_a_plain_reason() {
    let server = start().await;
    let (status, body) = call(server.port, "POST", "/api/v1/actions", &[JSON], r#"{"action":"explode"}"#).await;
    assert_eq!(status, 400);
    assert!(body["error"].as_str().unwrap().contains("not an action"));
    let (status, _) = call(server.port, "POST", "/api/v1/actions", &[("Content-Type", "text/plain")], r#"{"action":"next"}"#).await;
    assert_eq!(status, 415, "a web form cannot press buttons");
    let (status, _) = call(server.port, "POST", "/api/v1/actions", &[JSON, ("Origin", "https://example.com")], r#"{"action":"next"}"#).await;
    assert_eq!(status, 401, "another website cannot press buttons");
    let (status, _) = call(server.port, "GET", "/api/v1/nothing", &[], "").await;
    assert_eq!(status, 404);
    assert!(server.host.acted.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_token_carries_its_role() {
    let server = start().await;
    let viewer = server.pairing.create_token("Display", Role::Viewer, 0).unwrap();
    let presenter = server.pairing.create_token("Preacher", Role::Presenter, 0).unwrap();
    let bearer = |token: &str| format!("Bearer {token}");
    let (status, _) = call(server.port, "GET", "/api/v1/state", &[("Authorization", &bearer(&viewer))], "").await;
    assert_eq!(status, 200);
    let (status, body) = call(server.port, "POST", "/api/v1/actions", &[JSON, ("Authorization", &bearer(&viewer))], r#"{"action":"next"}"#).await;
    assert_eq!(status, 403);
    assert!(body["error"].as_str().unwrap().contains("viewer"));
    let (status, _) = call(server.port, "POST", "/api/v1/actions", &[JSON, ("Authorization", &bearer(&presenter))], r#"{"action":"next"}"#).await;
    assert_eq!(status, 200);
    let (status, _) = call(server.port, "POST", "/api/v1/actions", &[JSON, ("Authorization", &bearer(&presenter))], r#"{"action":"black","on":true}"#).await;
    assert_eq!(status, 403, "a presenter can move through the service but not blank the screen");
    let (status, _) = call(server.port, "GET", "/api/v1/state", &[("Authorization", "Bearer nonsense")], "").await;
    assert_eq!(status, 401);
    let acted = server.host.acted.lock().unwrap().clone();
    assert_eq!(acted.len(), 1);
    assert_eq!(acted[0].1, "API Preacher");
}

#[tokio::test]
async fn a_link_can_press_a_button_only_with_a_token() {
    let server = start().await;
    let (status, _) = call(server.port, "GET", "/api/v1/do/next", &[], "").await;
    assert_eq!(status, 403);
    let token = server.pairing.create_token("Stream Deck", Role::Operator, 0).unwrap();
    let (status, _) = call(server.port, "GET", &format!("/api/v1/do/black?on=true&token={token}"), &[], "").await;
    assert_eq!(status, 200);
    let (status, _) = call(server.port, "GET", &format!("/api/v1/do/stage_message?text=Wrap%20up&token={token}"), &[], "").await;
    assert_eq!(status, 200);
    let acted = server.host.acted.lock().unwrap().clone();
    assert_eq!(acted[0].0, Action::Black { on: Some(true) });
    assert_eq!(acted[1].0, Action::StageMessage { text: "Wrap up".into() });
}
