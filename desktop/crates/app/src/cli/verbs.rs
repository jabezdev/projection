use protocol::Action;
use serde_json::Value;

use super::client::Backend;

pub fn action_of(verb: &str, rest: &[String]) -> Result<Action, String> {
    let info = protocol::action_catalog().into_iter().find(|info| info.id == verb || Action::from_parts(verb, &[]).is_ok_and(|a| a.id() == info.id));
    let mut name = verb.to_string();
    let mut values: &[String] = rest;
    if let Some(info) = info.filter(|info| info.stateful) {
        match rest.first().map(String::as_str) {
            Some("on") => {
                name = format!("{}/on", info.id);
                values = &rest[1..];
            }
            Some("off") => {
                name = format!("{}/off", info.id);
                values = &rest[1..];
            }
            Some("toggle") => values = &rest[1..],
            _ => {}
        }
    }
    let args: Vec<Value> = values.iter().map(|v| Value::String(v.clone())).collect();
    Action::from_parts(&name, &args).map_err(|e| format!("{e}. See palto actions."))
}

pub fn request(verb: &str, rest: &[String], backend: &dyn Backend) -> Result<(u16, String), String> {
    match verb {
        "state" => backend.call("GET", "/api/v1/state", None),
        "actions" => backend.call("GET", "/api/v1/actions", None),
        "log" => {
            let count = rest.first().map(|n| n.parse::<usize>().map_err(|_| "log takes a number, for example: palto log 20".to_string())).transpose()?;
            backend.call("GET", &format!("/api/v1/log?limit={}", count.unwrap_or(50)), None)
        }
        other => {
            let action = action_of(other, rest)?;
            backend.call("POST", "/api/v1/actions", Some(&serde_json::to_string(&action).map_err(|e| e.to_string())?))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct Fake(RefCell<Vec<(String, String, Option<String>)>>);

    impl Backend for Fake {
        fn call(&self, method: &str, path: &str, body: Option<&str>) -> Result<(u16, String), String> {
            self.0.borrow_mut().push((method.into(), path.into(), body.map(str::to_string)));
            Ok((200, "{}".into()))
        }
    }

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|v| v.to_string()).collect()
    }

    #[test]
    fn words_become_actions() {
        assert_eq!(action_of("next", &[]), Ok(Action::Next));
        assert_eq!(action_of("black", &strings(&["on"])), Ok(Action::Black { on: Some(true) }));
        assert_eq!(action_of("freeze", &strings(&["off"])), Ok(Action::Freeze { on: Some(false) }));
        assert_eq!(action_of("logo", &strings(&["toggle"])), Ok(Action::Logo { on: None }));
        assert_eq!(action_of("prev", &[]), Ok(Action::Previous));
        assert_eq!(action_of("timer_start", &strings(&["300"])), Ok(Action::TimerStart { seconds: 300 }));
        assert_eq!(action_of("stage_message", &strings(&["Wrap up"])), Ok(Action::StageMessage { text: "Wrap up".into() }));
        assert!(action_of("timer_start", &[]).is_err());
        assert!(action_of("explode", &[]).unwrap_err().contains("palto actions"));
    }

    #[test]
    fn each_verb_is_one_request() {
        let fake = Fake::default();
        request("state", &[], &fake).unwrap();
        request("log", &strings(&["5"]), &fake).unwrap();
        request("black", &strings(&["on"]), &fake).unwrap();
        let calls = fake.0.borrow();
        assert_eq!(calls[0].1, "/api/v1/state");
        assert_eq!(calls[1].1, "/api/v1/log?limit=5");
        assert_eq!((calls[2].0.as_str(), calls[2].2.as_deref()), ("POST", Some(r#"{"action":"black","on":true}"#)));
        assert!(request("log", &strings(&["many"]), &fake).is_err());
    }
}
