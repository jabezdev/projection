mod output;
mod packets;
mod settings;

use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;

use crate::link::QUEUE;
pub use output::{DmxCommand, DmxStatus};
pub use settings::{DmxSettings, Level, Protocol, Scene, CHANNELS};

pub struct DmxLink {
    commands: mpsc::Sender<DmxCommand>,
    status: watch::Receiver<DmxStatus>,
    task: Option<JoinHandle<()>>,
}

impl DmxLink {
    pub fn spawn(settings: DmxSettings) -> Self {
        match output::destination(&settings) {
            Ok(target) => Self::spawn_to(settings, target),
            Err(message) => {
                let (commands, _) = mpsc::channel(1);
                let (_, status) = watch::channel(DmxStatus { health: crate::link::Health::failed(message), ..DmxStatus::default() });
                Self { commands, status, task: None }
            }
        }
    }

    fn spawn_to(settings: DmxSettings, target: std::net::SocketAddr) -> Self {
        let (commands, receiver) = mpsc::channel(QUEUE);
        let (sender, status) = watch::channel(DmxStatus::default());
        let task = Some(tokio::spawn(output::run(settings, target, receiver, sender)));
        Self { commands, status, task }
    }

    pub fn send(&self, command: DmxCommand) {
        if self.commands.try_send(command).is_err() {
            log::debug!("Lighting is not keeping up; a command was dropped");
        }
    }

    pub fn status(&self) -> DmxStatus {
        self.status.borrow().clone()
    }
}

impl Drop for DmxLink {
    fn drop(&mut self) {
        if let Some(task) = &self.task {
            task.abort();
        }
    }
}

#[cfg(test)]
mod tests;
