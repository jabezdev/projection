use std::time::Duration;

use anyhow::Result;
use protocol::{Action, Origin, Role};
use serde::Deserialize;
use serde_json::json;

use super::client::Convex;
use crate::actions::Dispatcher;

const WAIT: Duration = Duration::from_secs(4);

#[derive(Deserialize)]
struct Taken {
    action: serde_json::Value,
    by: String,
    role: String,
}

pub fn origin(by: &str, role: &str) -> Origin {
    let role = if role == "operator" { Role::Operator } else { Role::Presenter };
    Origin::device(format!("cloud {by}"), role)
}

pub async fn take(convex: &Convex, token: &str, actions: &Dispatcher) -> Result<usize> {
    let taken: Vec<Taken> = tokio::time::timeout(WAIT, convex.mutation("remote:take", json!({ "token": token }))).await??;
    for command in &taken {
        match serde_json::from_value::<Action>(command.action.clone()) {
            Ok(action) => {
                let _ = actions.act(action, &origin(&command.by, &command.role));
            }
            Err(e) => log::warn!("Cloud remote sent something PALTO does not know: {e}"),
        }
    }
    Ok(taken.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cloud_never_grants_more_than_presenter_unless_the_server_says_operator() {
        assert_eq!(origin("Anna", "operator").role, Role::Operator);
        assert_eq!(origin("Anna", "presenter").role, Role::Presenter);
        assert_eq!(origin("Anna", "root").role, Role::Presenter, "an unknown role gets the lowest control");
        assert_eq!(origin("Anna", "operator").source, "cloud Anna");
        assert!(!origin("Anna", "operator").local);
    }
}
