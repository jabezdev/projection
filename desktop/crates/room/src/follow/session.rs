use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use protocol::{EngineCommand, EngineEvent, ProgramState};
use tokio::sync::watch;
use tokio_tungstenite::tungstenite::Message;

use super::plan::{plan, Step};
use super::{Local, Shared, State, Status};
use crate::{Following, Room};

const CONNECT: Duration = Duration::from_secs(5);
const RETRY_FIRST: Duration = Duration::from_secs(1);
const RETRY_LONGEST: Duration = Duration::from_secs(10);

fn show(status: &Shared, state: State, message: Option<String>) {
    if let Ok(mut status) = status.lock() {
        *status = Status { state, message };
    }
}

fn wanted(room: &Room) -> Option<Following> {
    room.read(|s| s.saved.following.clone().filter(|f| f.enabled))
}

pub(super) async fn run(room: Arc<Room>, local: Arc<dyn Local>, status: Shared, mut shutdown: watch::Receiver<bool>) {
    let mut changes = room.subscribe();
    let mut retry = RETRY_FIRST;
    loop {
        let Some(target) = wanted(&room) else {
            show(&status, State::Off, None);
            tokio::select! {
                _ = shutdown.changed() => return,
                changed = changes.changed() => if changed.is_err() { return },
            }
            continue;
        };
        show(&status, State::Connecting, None);
        let outcome = follow(&room, &target, &local, &status, &mut changes, &mut shutdown).await;
        match outcome {
            Ended::Shutdown => return,
            Ended::Changed => retry = RETRY_FIRST,
            Ended::Lost(reason) => {
                log::warn!("Following {}: {reason}", target.address);
                show(&status, State::Connecting, Some(format!("{reason}. Trying again.")));
                tokio::select! {
                    _ = shutdown.changed() => return,
                    _ = tokio::time::sleep(retry) => {}
                }
                retry = (retry * 2).min(RETRY_LONGEST);
            }
        }
    }
}

enum Ended {
    Shutdown,
    Changed,
    Lost(String),
}

async fn follow(room: &Room, target: &Following, local: &Arc<dyn Local>, status: &Shared, changes: &mut watch::Receiver<u64>, shutdown: &mut watch::Receiver<bool>) -> Ended {
    let url = format!("ws://{}/ws?token={}", target.address, target.token);
    let connected = tokio::time::timeout(CONNECT, tokio_tungstenite::connect_async(url)).await;
    let socket = match connected {
        Ok(Ok((socket, _))) => socket,
        Ok(Err(e)) => return Ended::Lost(format!("Cannot follow {}: {e}", target.name)),
        Err(_) => return Ended::Lost(format!("{} did not answer", target.name)),
    };
    let (_, mut source) = socket.split();
    let mut remote_service: Option<String> = None;
    let mut remote_title = String::new();
    let mut applied = ProgramState::default();
    loop {
        tokio::select! {
            _ = shutdown.changed() => return Ended::Shutdown,
            changed = changes.changed() => {
                if changed.is_err() { return Ended::Shutdown; }
                if wanted(room).as_ref() != Some(target) { return Ended::Changed; }
            }
            message = source.next() => {
                let Some(message) = message else { return Ended::Lost(format!("{} closed the connection", target.name)) };
                let message = match message {
                    Ok(message) => message,
                    Err(e) => return Ended::Lost(format!("Lost {}: {e}", target.name)),
                };
                let Message::Text(text) = message else { continue };
                let Ok(event) = serde_json::from_str::<EngineEvent>(&text) else { continue };
                match event {
                    EngineEvent::ServiceChanged { service, .. } => {
                        remote_service = service.as_ref().map(|s| s.id().to_string());
                        remote_title = service.map(|s| s.service.title).unwrap_or_default();
                        if let Some(id) = remote_service.clone().filter(|id| local.service_id().as_deref() != Some(id)) {
                            if let Err(e) = local.command(EngineCommand::LoadService { service_id: id }) {
                                log::warn!("Loading the followed service: {e}");
                            }
                            applied = ProgramState::default();
                        }
                    }
                    EngineEvent::ProgramChanged { program_state, .. } => {
                        for step in plan(&applied, &program_state) {
                            let result = match step {
                                Step::Do(action) => local.act(action).map(|_| ()),
                                Step::Text(text) => local.command(EngineCommand::SetActiveText { text }),
                            };
                            if let Err(e) = result {
                                log::debug!("Following step refused: {e}");
                            }
                        }
                        applied = program_state;
                    }
                    _ => continue,
                }
                let missing = remote_service.as_ref().is_some_and(|id| local.service_id().as_ref() != Some(id));
                if missing {
                    show(status, State::Waiting, Some(format!("The service \"{remote_title}\" is not on this computer. Sync the library, then it follows by itself.")));
                } else {
                    show(status, State::Following, Some(target.name.clone()));
                }
            }
        }
    }
}
