mod packet;
mod send;
mod session;
mod state;

use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;

pub use packet::PORT;
pub use send::AtemCommand;
pub use state::{AtemStatus, Source};

use crate::link::{Health, LinkState, Retries, QUEUE};

pub struct AtemLink {
    commands: mpsc::Sender<AtemCommand>,
    status: watch::Receiver<AtemStatus>,
    task: JoinHandle<()>,
}

impl AtemLink {
    pub fn spawn(host: &str, port: u16) -> Self {
        let (commands, receiver) = mpsc::channel(QUEUE);
        let (sender, status) = watch::channel(AtemStatus::default());
        let task = tokio::spawn(keep_connected(host.to_string(), port, receiver, sender));
        Self { commands, status, task }
    }

    pub fn send(&self, command: AtemCommand) {
        if self.commands.try_send(command).is_err() {
            log::debug!("The ATEM is not keeping up; a command was dropped");
        }
    }

    pub fn status(&self) -> AtemStatus {
        self.status.borrow().clone()
    }
}

impl Drop for AtemLink {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn keep_connected(host: String, port: u16, mut commands: mpsc::Receiver<AtemCommand>, status: watch::Sender<AtemStatus>) {
    let mut retries = Retries::default();
    loop {
        status.send_modify(|s| s.health = Health::connecting("Connecting to the ATEM."));
        let outcome = session::run(&host, port, &mut commands, &status).await;
        let reached = status.borrow().health.state == LinkState::Connected;
        let Err(message) = outcome else { return };
        let (wait, news) = retries.failed(reached);
        if news {
            log::info!("ATEM: {message}");
        }
        status.send_modify(|s| *s = AtemStatus { health: Health::failed(message), ..AtemStatus::default() });
        tokio::time::sleep(wait).await;
    }
}

#[cfg(test)]
mod tests;
