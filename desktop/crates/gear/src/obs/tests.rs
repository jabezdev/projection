use std::time::Duration;

use tokio::net::TcpListener;

use super::fake::serve;
use super::*;
use crate::link::LinkState;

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
