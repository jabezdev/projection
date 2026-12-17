use std::sync::{Arc, RwLock};

use network_server::Host;
use protocol::{access_of_command, Action, CommandDomain, EngineCommand, EngineSnapshot, MediaAction, Origin};

use super::log::ActionLog;
use super::macros::Macros;
use crate::engine_host::EngineHandle;

struct Inner {
    engine: EngineHandle,
    snapshot: Arc<RwLock<EngineSnapshot>>,
    log: ActionLog,
    macros: Macros,
}

#[derive(Clone)]
pub struct Dispatcher {
    inner: Arc<Inner>,
}

fn quiet(command: &EngineCommand) -> bool {
    command.domain() == CommandDomain::Editor
        || matches!(command, EngineCommand::Seek { .. } | EngineCommand::Media { action: MediaAction::Seek { .. } | MediaAction::SetVolume { .. }, .. })
}

fn command_name(command: &EngineCommand) -> String {
    serde_json::to_value(command).ok().and_then(|v| v.get("type").and_then(|t| t.as_str().map(str::to_string))).unwrap_or_else(|| "command".into())
}

impl Dispatcher {
    pub fn new(engine: EngineHandle, snapshot: Arc<RwLock<EngineSnapshot>>, macros: Macros) -> Self {
        Self { inner: Arc::new(Inner { engine, snapshot, log: ActionLog::default(), macros }) }
    }

    pub(super) fn macros(&self) -> &Macros {
        &self.inner.macros
    }

    pub fn macro_list(&self) -> Vec<protocol::Macro> {
        self.inner.macros.list()
    }

    pub fn save_macros(&self, macros: Vec<protocol::Macro>) -> Result<Vec<protocol::Macro>, String> {
        self.inner.macros.save(macros)
    }

    pub fn start_macros(&self) {
        self.inner.macros.run_on_start(self);
    }

    pub fn latest(&self, limit: usize) -> Vec<super::log::LogEntry> {
        self.inner.log.latest(limit)
    }

    fn state(&self) -> Result<EngineSnapshot, String> {
        self.inner.snapshot.read().map(|s| s.clone()).map_err(|_| "snapshot lock poisoned".into())
    }

    fn perform(&self, action: &Action, origin: &Origin) -> Result<bool, String> {
        let needed = action.info().access;
        if !origin.role.allows(needed) {
            return Err(format!("{} is a {}, which cannot do that", origin.source, origin.role.label()));
        }
        match action {
            Action::RunMacro { macro_id } => self.inner.macros.run(self, macro_id).map(|()| true),
            Action::StopMacros => {
                self.inner.macros.stop();
                Ok(true)
            }
            other => {
                let commands = other.commands(&self.state()?)?;
                let changed = !commands.is_empty();
                for command in commands {
                    self.inner.engine.command(command)?;
                }
                Ok(changed)
            }
        }
    }

    pub fn act(&self, action: Action, origin: &Origin) -> Result<bool, String> {
        let result = self.perform(&action, origin);
        if let Err(message) = &result {
            log::warn!("{}: {} refused: {message}", origin.source, action.id());
        }
        self.inner.log.record(crate::now_ms(), &origin.source, action.describe(), &result);
        result
    }

    pub fn command(&self, command: EngineCommand, origin: &Origin) -> Result<(), String> {
        let result = if origin.allows(access_of_command(&command)) {
            self.inner.engine.command(command.clone())
        } else if access_of_command(&command).is_none() {
            Err(format!("{} cannot send {} from outside this computer", origin.source, command_name(&command)))
        } else {
            Err(format!("{} is a {}, which cannot do that", origin.source, origin.role.label()))
        };
        if !quiet(&command) || result.is_err() {
            self.inner.log.record(crate::now_ms(), &origin.source, command_name(&command), &result.clone().map(|()| true));
        }
        result
    }
}

impl Host for Dispatcher {
    fn snapshot(&self) -> EngineSnapshot {
        self.state().unwrap_or_default()
    }

    fn command(&self, command: EngineCommand, origin: &Origin) -> Result<(), String> {
        Dispatcher::command(self, command, origin)
    }

    fn act(&self, action: Action, origin: &Origin) -> Result<bool, String> {
        Dispatcher::act(self, action, origin)
    }

    fn log(&self, limit: usize) -> serde_json::Value {
        serde_json::json!(self.latest(limit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_engine::EngineInput;
    use protocol::{DisplayMode, Role};

    fn dispatcher() -> (Dispatcher, crossbeam::channel::Receiver<EngineInput>, Arc<RwLock<EngineSnapshot>>) {
        let (engine, inputs) = EngineHandle::channel();
        let snapshot: Arc<RwLock<EngineSnapshot>> = Arc::default();
        let dir = std::env::temp_dir().join(format!("palto-dispatch-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let (macros, _) = Macros::load(&dir, 0);
        (Dispatcher::new(engine, snapshot.clone(), macros), inputs, snapshot)
    }

    fn sent(inputs: &crossbeam::channel::Receiver<EngineInput>) -> Vec<EngineCommand> {
        inputs.try_iter().filter_map(|input| if let EngineInput::Command(c) = input { Some(c) } else { None }).collect()
    }

    #[test]
    fn setting_a_state_that_already_holds_sends_nothing() {
        let (dispatcher, inputs, snapshot) = dispatcher();
        let key = Origin::local("key");
        assert_eq!(dispatcher.act(Action::Black { on: Some(true) }, &key), Ok(true));
        assert!(matches!(sent(&inputs).as_slice(), [EngineCommand::ToggleBlack]));
        snapshot.write().unwrap().program_state.display = DisplayMode::Black;
        assert_eq!(dispatcher.act(Action::Black { on: Some(true) }, &key), Ok(false));
        assert!(sent(&inputs).is_empty());
    }

    #[test]
    fn roles_are_enforced_and_every_try_is_logged() {
        let (dispatcher, inputs, _) = dispatcher();
        let presenter = Origin::device("phone Anna", Role::Presenter);
        assert_eq!(dispatcher.act(Action::Next, &presenter), Ok(true));
        assert!(dispatcher.act(Action::Black { on: Some(true) }, &presenter).unwrap_err().contains("presenter"));
        assert!(dispatcher.command(EngineCommand::ToggleBlack, &presenter).is_err());
        assert!(dispatcher.command(EngineCommand::SetBackground { path: "/etc/passwd".into() }, &presenter).is_err());
        assert!(dispatcher.command(EngineCommand::SetBackground { path: "bg.png".into() }, &Origin::local("operator window")).is_ok());
        assert_eq!(sent(&inputs).len(), 2);
        let log = dispatcher.latest(10);
        assert_eq!(log.iter().map(|e| (e.source.as_str(), e.what.as_str(), e.ok)).collect::<Vec<_>>(), [
            ("phone Anna", "next", true),
            ("phone Anna", "black on", false),
            ("phone Anna", "toggle_black", false),
            ("phone Anna", "set_background", false),
            ("operator window", "set_background", true),
        ]);
    }

    #[test]
    fn a_macro_runs_its_steps_in_order_and_can_be_stopped() {
        let (dispatcher, inputs, _) = dispatcher();
        let saved = dispatcher
            .save_macros(vec![protocol::Macro {
                id: String::new(),
                name: "Open".into(),
                on_start: false,
                steps: vec![protocol::MacroStep::Do { action: Action::Next }, protocol::MacroStep::Wait { ms: 20 }, protocol::MacroStep::Do { action: Action::Previous }],
            }])
            .unwrap();
        assert_eq!(dispatcher.act(Action::RunMacro { macro_id: saved[0].id.clone() }, &Origin::local("key")), Ok(true));
        std::thread::sleep(std::time::Duration::from_millis(400));
        assert!(matches!(sent(&inputs).as_slice(), [EngineCommand::Next, EngineCommand::Prev]));
        assert!(dispatcher.act(Action::RunMacro { macro_id: "nope".into() }, &Origin::local("key")).is_err());
        assert!(dispatcher.latest(20).iter().any(|e| e.source == "macro Open" && e.what == "previous"));
    }
}
