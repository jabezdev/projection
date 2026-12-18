mod exchange;
mod protocol;
mod status;

use std::time::Duration;

use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;

pub use exchange::Target;
pub use protocol::PORT;
pub use status::{Power, ProjectorStatus};

use crate::link::{Health, Retries, QUEUE};

const POLL: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectorCommand {
    Power(bool),
    Blank(bool),
}

impl ProjectorCommand {
    fn wire(&self) -> (&'static str, String) {
        match self {
            ProjectorCommand::Power(on) => ("POWR", if *on { "1" } else { "0" }.into()),
            ProjectorCommand::Blank(on) => ("AVMT", if *on { "11" } else { "10" }.into()),
        }
    }

    fn describe(&self) -> String {
        match self {
            ProjectorCommand::Power(true) => "switch on".into(),
            ProjectorCommand::Power(false) => "switch off".into(),
            ProjectorCommand::Blank(true) => "blank the picture".into(),
            ProjectorCommand::Blank(false) => "show the picture".into(),
        }
    }
}

pub struct ProjectorLink {
    commands: mpsc::Sender<ProjectorCommand>,
    status: watch::Receiver<ProjectorStatus>,
    task: JoinHandle<()>,
}

impl ProjectorLink {
    pub fn spawn(target: Target) -> Self {
        let (commands, receiver) = mpsc::channel(QUEUE);
        let (sender, status) = watch::channel(ProjectorStatus::default());
        let task = tokio::spawn(keep_polling(target, receiver, sender));
        Self { commands, status, task }
    }

    pub fn send(&self, command: ProjectorCommand) {
        if self.commands.try_send(command).is_err() {
            log::debug!("A projector is not keeping up; a command was dropped");
        }
    }

    pub fn status(&self) -> ProjectorStatus {
        self.status.borrow().clone()
    }
}

impl Drop for ProjectorLink {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn poll(target: &Target, change: Option<&ProjectorCommand>, status: &watch::Sender<ProjectorStatus>) -> Result<(), String> {
    let mut asked: Vec<(&str, String)> = Vec::new();
    if let Some(command) = change {
        asked.push(command.wire());
    }
    asked.extend(status::QUERIES.iter().map(|(name, argument)| (*name, argument.to_string())));
    let borrowed: Vec<(&str, &str)> = asked.iter().map(|(name, argument)| (*name, argument.as_str())).collect();
    let replies = exchange::exchange(target, &borrowed).await?;
    status.send_modify(|s| {
        s.problem = None;
        if let (Some(command), Some(first)) = (change, replies.first()) {
            if let Err(fault) = &first.value {
                s.problem = Some(format!("The projector could not {}: {}.", command.describe(), fault.describe()));
            }
        }
        status::read(s, &replies);
        s.health = Health::connected("Connected to the projector.");
    });
    Ok(())
}

async fn keep_polling(target: Target, mut commands: mpsc::Receiver<ProjectorCommand>, status: watch::Sender<ProjectorStatus>) {
    let mut retries = Retries::default();
    let mut change: Option<ProjectorCommand> = None;
    status.send_modify(|s| s.health = Health::connecting("Connecting to the projector."));
    loop {
        let wait = match poll(&target, change.as_ref(), &status).await {
            Ok(()) => {
                retries.succeeded();
                POLL
            }
            Err(message) => {
                let (wait, news) = retries.failed(false);
                if news {
                    log::info!("Projector {}: {message}", target.host);
                }
                status.send_modify(|s| s.health = Health::failed(message));
                wait
            }
        };
        change = tokio::select! {
            command = commands.recv() => match command {
                Some(command) => Some(command),
                None => return,
            },
            _ = tokio::time::sleep(wait) => None,
        };
    }
}

#[cfg(test)]
mod tests;
