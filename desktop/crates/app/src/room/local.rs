use protocol::{Action, EngineCommand, Origin};
use room::follow::Local;

use crate::actions::Dispatcher;

pub struct Followed(pub Dispatcher);

fn origin() -> Origin {
    Origin::local("following another PALTO")
}

impl Local for Followed {
    fn act(&self, action: Action) -> Result<bool, String> {
        self.0.act(action, &origin())
    }

    fn command(&self, command: EngineCommand) -> Result<(), String> {
        self.0.command(command, &origin())
    }

    fn service_id(&self) -> Option<String> {
        network_server::Host::snapshot(&self.0).service.map(|s| s.id().to_string())
    }
}
