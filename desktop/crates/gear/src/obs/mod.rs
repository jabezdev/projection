mod auth;
#[cfg(test)]
pub(crate) mod fake;
mod message;
mod session;
mod status;

use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;

use crate::link::{Health, LinkState, Retries, QUEUE};
pub use status::{ObsCommand, ObsStatus};

pub struct ObsLink {
    commands: mpsc::Sender<ObsCommand>,
    status: watch::Receiver<ObsStatus>,
    task: JoinHandle<()>,
}

impl ObsLink {
    pub fn spawn(host: &str, port: u16, password: &str) -> Self {
        let (commands, receiver) = mpsc::channel(QUEUE);
        let (sender, status) = watch::channel(ObsStatus::default());
        let target = session::Target { url: format!("ws://{host}:{port}"), password: password.to_string() };
        let task = tokio::spawn(keep_connected(target, receiver, sender));
        Self { commands, status, task }
    }

    pub fn send(&self, command: ObsCommand) {
        if self.commands.try_send(command).is_err() {
            log::debug!("OBS is not keeping up; a command was dropped");
        }
    }

    pub fn status(&self) -> ObsStatus {
        self.status.borrow().clone()
    }

    pub fn watch(&self) -> watch::Receiver<ObsStatus> {
        self.status.clone()
    }
}

impl Drop for ObsLink {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn keep_connected(target: session::Target, mut commands: mpsc::Receiver<ObsCommand>, status: watch::Sender<ObsStatus>) {
    let mut retries = Retries::default();
    loop {
        status.send_modify(|s| s.health = Health::connecting("Connecting to OBS."));
        let outcome = session::run(&target, &mut commands, &status).await;
        let reached = status.borrow().health.state == LinkState::Connected;
        let Err(message) = outcome else { return };
        let (wait, news) = retries.failed(reached);
        if news {
            log::info!("OBS: {message}");
        }
        status.send_modify(|s| *s = ObsStatus { health: Health::failed(message), ..ObsStatus::default() });
        tokio::time::sleep(wait).await;
    }
}

#[cfg(test)]
mod tests;
