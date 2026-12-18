mod http;
mod settings;
mod text_file;

use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;

use crate::link::{Health, QUEUE};
pub use settings::{Kind, PresentersSettings, Request, Target};
pub use text_file::write_text;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresenterCommand {
    Next,
    Previous,
    Clear,
    Probe,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize)]
pub struct PresenterStatus {
    pub health: Health,
}

pub struct PresenterLink {
    commands: mpsc::Sender<PresenterCommand>,
    status: watch::Receiver<PresenterStatus>,
    task: JoinHandle<()>,
}

impl PresenterLink {
    pub fn spawn(target: Target) -> Self {
        let (commands, receiver) = mpsc::channel(QUEUE);
        let (sender, status) = watch::channel(PresenterStatus::default());
        let task = tokio::spawn(drive(target, receiver, sender));
        Self { commands, status, task }
    }

    pub fn send(&self, command: PresenterCommand) {
        if self.commands.try_send(command).is_err() {
            log::debug!("A presenter is not keeping up; a command was dropped");
        }
    }

    pub fn status(&self) -> PresenterStatus {
        self.status.borrow().clone()
    }
}

impl Drop for PresenterLink {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn attempt(target: &Target, request: &Request, status: &watch::Sender<PresenterStatus>, told: &mut bool, worked: &str) {
    match http::send(&target.host, target.port(), request).await {
        Ok(()) => {
            *told = false;
            status.send_modify(|s| s.health = Health::connected(worked));
        }
        Err(message) => {
            if !*told {
                log::info!("Presenter {}: {message}", target.name);
                *told = true;
            }
            status.send_modify(|s| s.health = Health::failed(message));
        }
    }
}

async fn drive(target: Target, mut commands: mpsc::Receiver<PresenterCommand>, status: watch::Sender<PresenterStatus>) {
    let mut told = false;
    match target.probe() {
        Some(probe) => {
            status.send_modify(|s| s.health = Health::connecting("Checking the connection."));
            attempt(&target, &probe, &status, &mut told, "Connected.").await;
        }
        None => status.send_modify(|s| s.health = Health::connecting("Ready. It is checked when the first command is sent.")),
    }
    while let Some(command) = commands.recv().await {
        let request = match command {
            PresenterCommand::Next => Some(target.next()),
            PresenterCommand::Previous => Some(target.previous()),
            PresenterCommand::Clear => Some(target.clear()),
            PresenterCommand::Probe => target.probe(),
        };
        let Some(request) = request.filter(|r| !r.path.is_empty()) else { continue };
        attempt(&target, &request, &status, &mut told, "Last command worked.").await;
    }
}

#[cfg(test)]
mod tests;
