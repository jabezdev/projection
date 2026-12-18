use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::*;
use crate::presenters::{Kind, PresentersSettings, Request, Target};

async fn server() -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let log = seen.clone();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let log = log.clone();
            tokio::spawn(async move {
                let mut bytes = vec![0u8; 1024];
                let read = stream.read(&mut bytes).await.unwrap_or(0);
                log.lock().unwrap().push(String::from_utf8_lossy(&bytes[..read]).lines().next().unwrap_or_default().to_string());
                let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n").await;
            });
        }
    });
    (port, seen)
}

fn shown(look: Look, item: usize, step: u32, text: &str) -> Observed {
    Observed { look, text: text.into(), item: Some(item), step: Some(step), hidden: false }
}

async fn wait_for(seen: &Arc<Mutex<Vec<String>>>, count: usize) -> Vec<String> {
    for _ in 0..200 {
        if seen.lock().unwrap().len() >= count {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    seen.lock().unwrap().clone()
}

#[tokio::test]
async fn presenters_follow_the_steps_and_the_text_file_follows_the_words() {
    let (port, seen) = server().await;
    let dir = std::env::temp_dir().join(format!("palto-gear-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("slide.txt");
    let (gear, actor) = Gear::channel();
    tokio::spawn(actor.run());
    let path = |name: &str| Request { method: "GET".into(), path: name.into(), body: String::new() };
    let target = Target { name: "Hall".into(), enabled: true, kind: Kind::Custom, host: "127.0.0.1".into(), port, next: path("/next"), previous: path("/previous"), clear: path("/clear") };
    gear.configure(GearConfig { presenters: PresentersSettings { enabled: true, targets: vec![target], text_file: file.to_str().unwrap().into() }, ..GearConfig::default() });

    gear.observed(shown(Look::Song, 1, 0, "First"));
    gear.observed(shown(Look::Song, 1, 1, "Second"));
    gear.observed(Observed { look: Look::Black, text: String::new(), item: Some(1), step: Some(1), hidden: true });
    let lines = wait_for(&seen, 2).await;
    assert_eq!(lines, ["GET /next HTTP/1.1", "GET /clear HTTP/1.1"]);
    for _ in 0..100 {
        if std::fs::read_to_string(&file).is_ok_and(|text| text.is_empty()) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "");
    assert!(gear.status().presenters.len() == 1);
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn nothing_happens_while_everything_is_off() {
    let (gear, actor) = Gear::channel();
    tokio::spawn(actor.run());
    gear.configure(GearConfig::default());
    gear.observed(shown(Look::Song, 0, 0, "Words"));
    gear.act(GearAction::AtemCut);
    gear.act(GearAction::ProjectorsPower(true));
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(gear.status(), GearStatus::default());
}

#[tokio::test]
async fn obs_is_switched_when_the_look_changes_and_again_when_it_reconnects() {
    let (port, mut seen) = crate::obs::fake::serve(None).await;
    let (gear, actor) = Gear::channel();
    tokio::spawn(actor.run());
    let mut config = GearConfig { obs: ObsSettings { enabled: true, port, ..ObsSettings::default() }, ..GearConfig::default() };
    config.looks.insert(Look::Song, LookActions { obs_scene: "Lyrics".into(), ..LookActions::default() });
    config.looks.insert(Look::Black, LookActions { obs_scene: "Camera".into(), ..LookActions::default() });
    gear.observed(shown(Look::Song, 0, 0, "Words"));
    gear.configure(config);

    let mut scenes = Vec::new();
    while scenes.is_empty() {
        let request = tokio::time::timeout(Duration::from_secs(5), seen.recv()).await.expect("no request").unwrap();
        if request["d"]["requestType"] == "SetCurrentProgramScene" {
            scenes.push(request["d"]["requestData"]["sceneName"].as_str().unwrap().to_string());
        }
    }
    assert_eq!(scenes, ["Lyrics"], "the look that was already on air is applied once OBS is connected");

    gear.observed(Observed { look: Look::Black, text: String::new(), item: Some(0), step: Some(0), hidden: true });
    loop {
        let request = tokio::time::timeout(Duration::from_secs(5), seen.recv()).await.expect("no request").unwrap();
        if request["d"]["requestType"] == "SetCurrentProgramScene" {
            assert_eq!(request["d"]["requestData"]["sceneName"], "Camera");
            break;
        }
    }
    assert!(gear.status().obs.is_some_and(|obs| obs.scenes.len() == 2));
}
