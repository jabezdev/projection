use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use network_server::pairing::Pairing;
use network_server::{Identity, Listen, RemoteServer};
use protocol::{EngineEvent, EngineSnapshot, ProgramState, StageFeed, StageState};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::{broadcast, watch};

async fn next(socket: &mut (impl StreamExt<Item = Result<tokio_tungstenite::tungstenite::Message, tokio_tungstenite::tungstenite::Error>> + Unpin)) -> StageFeed {
    loop {
        let message = tokio::time::timeout(Duration::from_secs(5), socket.next()).await.unwrap().unwrap().unwrap();
        if message.is_text() {
            return serde_json::from_str(message.to_text().unwrap()).unwrap();
        }
    }
}

#[tokio::test]
async fn a_phone_reads_the_stage_page_and_its_feed() {
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let (_listen, listen_rx) = watch::channel(Listen { lan: false, feed: false, stage: true, port });
    let (events, _) = broadcast::channel(16);
    let program = ProgramState { active_text: "Amazing grace".into(), stage: StageState { message: "Wrap up".into(), timer: None }, ..ProgramState::default() };
    let snapshot = EngineSnapshot { program_state: program, ..EngineSnapshot::default() };
    let (_shutdown, shutdown_rx) = watch::channel(false);
    let pairing = Arc::new(Pairing::load(std::env::temp_dir().join(format!("palto-stage-test-{port}.json"))));
    let identity = Identity { name: "Church PC".into(), version: "0.2.0".into() };
    let server = RemoteServer::new(listen_rx, Arc::new(|_| Ok(())), events.clone(), Arc::new(move || snapshot.clone()), pairing, identity, shutdown_rx);
    let status = server.status();
    tokio::spawn(server.run());
    tokio::time::sleep(Duration::from_millis(200)).await;

    let mut http = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    http.write_all(b"GET /stage HTTP/1.1\r\nHost: x\r\n\r\n").await.unwrap();
    let mut page = String::new();
    http.read_to_string(&mut page).await.unwrap();
    assert!(page.starts_with("HTTP/1.1 200 OK") && page.contains("PALTO stage"));

    let (mut socket, _) = tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{port}/stage/v1")).await.unwrap();
    let first = next(&mut socket).await;
    assert_eq!((first.seq, first.text.as_str(), first.message.as_str()), (1, "Amazing grace", "Wrap up"));
    assert_eq!(status.lock().unwrap().stage_clients.len(), 1);

    events.send(EngineEvent::ProgramChanged { program_state: ProgramState { active_text: "Amazing grace".into(), stage: StageState { message: "Wrap up".into(), timer: None }, ..ProgramState::default() }, version: 2 }).unwrap();
    events.send(EngineEvent::ProgramChanged { program_state: ProgramState { active_text: "How sweet the sound".into(), ..ProgramState::default() }, version: 3 }).unwrap();
    let second = next(&mut socket).await;
    assert_eq!((second.seq, second.text.as_str(), second.message.as_str()), (2, "How sweet the sound", ""), "unchanged content is not sent again");

    drop(socket);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(status.lock().unwrap().stage_clients.is_empty());
}
