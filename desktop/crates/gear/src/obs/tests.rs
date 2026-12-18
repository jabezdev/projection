use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::Message;

use super::*;
use crate::link::LinkState;

async fn serve(password: Option<&'static str>) -> (u16, tokio::sync::mpsc::UnboundedReceiver<Value>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let (seen, requests) = tokio::sync::mpsc::unbounded_channel();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let seen = seen.clone();
            tokio::spawn(async move {
                let Ok(mut socket) = tokio_tungstenite::accept_async(stream).await else { return };
                let hello = match password {
                    Some(_) => json!({ "op": 0, "d": { "rpcVersion": 1, "authentication": { "challenge": "c", "salt": "s" } } }),
                    None => json!({ "op": 0, "d": { "rpcVersion": 1 } }),
                };
                socket.send(Message::text(hello.to_string())).await.unwrap();
                let Some(Ok(Message::Text(identify))) = socket.next().await else { return };
                let identify: Value = serde_json::from_str(identify.as_str()).unwrap();
                if let Some(password) = password {
                    if identify["d"]["authentication"] != json!(super::auth::answer(password, "s", "c")) {
                        let _ = socket.close(None).await;
                        return;
                    }
                }
                socket.send(Message::text(json!({ "op": 2, "d": { "negotiatedRpcVersion": 1 } }).to_string())).await.unwrap();
                while let Some(Ok(Message::Text(text))) = socket.next().await {
                    let request: Value = serde_json::from_str(text.as_str()).unwrap();
                    let d = &request["d"];
                    let data = match d["requestType"].as_str().unwrap() {
                        "GetSceneList" => json!({ "currentProgramSceneName": "Camera", "scenes": [{ "sceneName": "Lyrics", "sceneIndex": 0 }, { "sceneName": "Camera", "sceneIndex": 1 }] }),
                        "GetStreamStatus" => json!({ "outputActive": true }),
                        "GetRecordStatus" => json!({ "outputActive": false }),
                        _ => Value::Null,
                    };
                    let ok = d["requestData"]["sceneName"] != "Missing";
                    let reply = json!({ "op": 7, "d": { "requestType": d["requestType"], "requestId": d["requestId"], "requestStatus": { "result": ok, "code": if ok { 100 } else { 600 }, "comment": "No scene was found" }, "responseData": data } });
                    socket.send(Message::text(reply.to_string())).await.unwrap();
                    let _ = seen.send(request);
                }
            });
        }
    });
    (port, requests)
}

async fn until(link: &ObsLink, done: impl Fn(&ObsStatus) -> bool) -> ObsStatus {
    for _ in 0..200 {
        let status = link.status();
        if done(&status) {
            return status;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("never reached the expected state: {:?}", link.status());
}

#[tokio::test]
async fn connects_reads_scenes_and_switches() {
    let (port, mut seen) = serve(None).await;
    let link = ObsLink::spawn("127.0.0.1", port, "");
    let status = until(&link, |s| !s.scenes.is_empty() && s.streaming).await;
    assert_eq!(status.health.state, LinkState::Connected);
    assert_eq!(status.scenes, ["Camera", "Lyrics"]);
    assert_eq!(status.scene.as_deref(), Some("Camera"));
    assert!(!status.recording);

    link.send(ObsCommand::Scene("Lyrics".into()));
    loop {
        let request = seen.recv().await.unwrap();
        if request["d"]["requestType"] == "SetCurrentProgramScene" {
            assert_eq!(request["d"]["requestData"]["sceneName"], "Lyrics");
            break;
        }
    }
}

#[tokio::test]
async fn a_rejected_command_is_reported_not_fatal() {
    let (port, _seen) = serve(None).await;
    let link = ObsLink::spawn("127.0.0.1", port, "");
    until(&link, |s| !s.scenes.is_empty()).await;
    link.send(ObsCommand::Scene("Missing".into()));
    let status = until(&link, |s| s.problem.is_some()).await;
    assert_eq!(status.health.state, LinkState::Connected);
    assert_eq!(status.problem.as_deref(), Some("OBS could not switch to the scene Missing: No scene was found"));
}

#[tokio::test]
async fn a_password_is_answered_and_a_wrong_one_is_refused() {
    let (port, _seen) = serve(Some("secret")).await;
    let good = ObsLink::spawn("127.0.0.1", port, "secret");
    until(&good, |s| s.health.state == LinkState::Connected).await;
    let none = ObsLink::spawn("127.0.0.1", port, "");
    let status = until(&none, |s| s.health.state == LinkState::Failed).await;
    assert!(status.health.message.contains("password"));
    let wrong = ObsLink::spawn("127.0.0.1", port, "wrong");
    let status = until(&wrong, |s| s.health.state == LinkState::Failed).await;
    assert!(status.health.message.contains("closed the connection"));
}

#[tokio::test]
async fn nothing_listening_fails_politely_and_commands_do_not_block() {
    let port = {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        listener.local_addr().unwrap().port()
    };
    let link = ObsLink::spawn("127.0.0.1", port, "");
    let status = until(&link, |s| s.health.state == LinkState::Failed).await;
    assert!(status.health.message.starts_with("Cannot reach OBS"));
    for _ in 0..100 {
        link.send(ObsCommand::StartRecording);
    }
}
