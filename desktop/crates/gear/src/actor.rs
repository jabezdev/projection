use std::time::Duration;

use tokio::sync::{mpsc, watch};

use crate::config::GearConfig;
use crate::devices::{Devices, GearAction};
use crate::observe::{presenter_step, Observed};
use crate::presenters::write_text;
use crate::status::GearStatus;

const TICK: Duration = Duration::from_millis(500);
const QUEUE: usize = 64;

pub enum Message {
    Configure(GearConfig),
    Observed(Observed),
    Do(GearAction),
}

#[derive(Clone)]
pub struct Gear {
    messages: mpsc::Sender<Message>,
    status: watch::Receiver<GearStatus>,
}

pub struct Actor {
    messages: mpsc::Receiver<Message>,
    status: watch::Sender<GearStatus>,
}

impl Gear {
    pub fn channel() -> (Gear, Actor) {
        let (messages, receiver) = mpsc::channel(QUEUE);
        let (sender, status) = watch::channel(GearStatus::default());
        (Gear { messages, status }, Actor { messages: receiver, status: sender })
    }

    pub fn configure(&self, config: GearConfig) {
        self.post(Message::Configure(config));
    }

    pub fn observed(&self, observed: Observed) {
        self.post(Message::Observed(observed));
    }

    pub fn act(&self, action: GearAction) {
        self.post(Message::Do(action));
    }

    pub fn status(&self) -> GearStatus {
        self.status.borrow().clone()
    }

    fn post(&self, message: Message) {
        if self.messages.try_send(message).is_err() {
            log::debug!("Production gear is not keeping up; a message was dropped");
        }
    }
}

impl Actor {
    pub async fn run(mut self) {
        let mut devices = Devices::default();
        let mut last: Option<Observed> = None;
        let mut file_problem: Option<String> = None;
        let mut tick = tokio::time::interval(TICK);
        loop {
            tokio::select! {
                message = self.messages.recv() => {
                    let Some(message) = message else { return };
                    match message {
                        Message::Configure(config) => {
                            devices.configure(config);
                            file_problem = match &last {
                                Some(now) => write_file(&devices, &now.text).await,
                                None => None,
                            };
                        }
                        Message::Do(action) => devices.act(action),
                        Message::Observed(now) => {
                            handle(&mut devices, last.as_ref(), &now, &mut file_problem).await;
                            last = Some(now);
                        }
                    }
                }
                _ = tick.tick() => {
                    if let Some(now) = &last {
                        devices.sync(now.look);
                    }
                }
            }
            let mut current = devices.status();
            current.text_file_problem = file_problem.clone();
            self.status.send_if_modified(|status| {
                let changed = *status != current;
                if changed {
                    *status = current;
                }
                changed
            });
        }
    }
}

async fn handle(devices: &mut Devices, before: Option<&Observed>, now: &Observed, file_problem: &mut Option<String>) {
    match before {
        Some(before) => {
            if before.look != now.look {
                devices.apply_look(now.look);
            }
            if let Some(command) = presenter_step(before, now) {
                devices.present(command);
            }
        }
        None => devices.apply_look(now.look),
    }
    if before.is_none_or(|b| b.text != now.text) {
        *file_problem = write_file(devices, &now.text).await;
    }
}

async fn write_file(devices: &Devices, text: &str) -> Option<String> {
    let path = devices.text_file();
    if path.is_empty() {
        return None;
    }
    write_text(path, text).await.err()
}
