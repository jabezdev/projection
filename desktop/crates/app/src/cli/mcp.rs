use std::io::{BufRead, Write};
use std::time::{Duration, Instant};

use protocol::{Access, ActionInfo};
use serde_json::{json, Map, Value};

use super::client::{Backend, Connection};

const VERSION: &str = "2024-11-05";
const CALLS_PER_MINUTE: usize = 120;

pub fn level(args: &[String]) -> Result<Access, String> {
    match args {
        [] => Ok(Access::View),
        [flag, value] if flag == "--allow" => match value.as_str() {
            "view" => Ok(Access::View),
            "navigate" => Ok(Access::Navigate),
            "operate" => Ok(Access::Operate),
            _ => Err("--allow takes view, navigate or operate".into()),
        },
        _ => Err("Use: palto mcp [--allow view|navigate|operate]".into()),
    }
}

pub struct Limiter {
    calls: std::collections::VecDeque<Instant>,
}

impl Limiter {
    pub fn new() -> Self {
        Self { calls: std::collections::VecDeque::new() }
    }

    pub fn allow(&mut self, now: Instant) -> bool {
        while self.calls.front().is_some_and(|at| now.duration_since(*at) > Duration::from_secs(60)) {
            self.calls.pop_front();
        }
        if self.calls.len() >= CALLS_PER_MINUTE {
            return false;
        }
        self.calls.push_back(now);
        true
    }
}

fn tool_for(info: &ActionInfo) -> Value {
    let mut properties = Map::new();
    let mut required = Vec::new();
    for param in info.params {
        properties.insert(param.name.into(), json!({ "type": if param.number { "integer" } else { "string" } }));
        required.push(param.name);
    }
    if info.stateful {
        properties.insert("on".into(), json!({ "type": "boolean", "description": "true to turn it on, false to turn it off. Leave out to switch it." }));
    }
    json!({
        "name": format!("palto_{}", info.id),
        "description": format!("{}. Changes what the congregation sees or hears.", info.label),
        "inputSchema": { "type": "object", "properties": properties, "required": required },
        "annotations": { "readOnlyHint": false, "destructiveHint": false },
    })
}

pub fn tools(level: Access) -> Vec<Value> {
    let mut tools = vec![
        json!({ "name": "palto_state", "description": "What is on the projection screen right now: the item, the slide text, black, logo, frozen, cleared layers, media and the stage timer.", "inputSchema": { "type": "object", "properties": {} }, "annotations": { "readOnlyHint": true } }),
        json!({ "name": "palto_log", "description": "The latest actions run in PALTO and who ran them.", "inputSchema": { "type": "object", "properties": { "count": { "type": "integer" } } }, "annotations": { "readOnlyHint": true } }),
    ];
    tools.extend(protocol::action_catalog().iter().filter(|info| info.access <= level && info.access > Access::View && !matches!(info.id, "run_macro" | "stop_macros")).map(tool_for));
    tools
}

fn text(body: String, error: bool) -> Value {
    json!({ "content": [{ "type": "text", "text": body }], "isError": error })
}

pub fn call(name: &str, arguments: &Value, level: Access, backend: &dyn Backend) -> Value {
    let reply = |result: Result<(u16, String), String>| match result {
        Ok((status, body)) => text(body, !(200..300).contains(&status)),
        Err(message) => text(message, true),
    };
    match name {
        "palto_state" => reply(backend.call("GET", "/api/v1/state", None)),
        "palto_log" => reply(backend.call("GET", &format!("/api/v1/log?limit={}", arguments.get("count").and_then(Value::as_u64).unwrap_or(50).min(750)), None)),
        other => {
            let id = other.strip_prefix("palto_").unwrap_or(other);
            match protocol::action_catalog().into_iter().find(|info| info.id == id && info.access <= level && info.access > Access::View) {
                Some(info) => {
                    let mut fields = arguments.as_object().cloned().unwrap_or_default();
                    fields.insert("action".into(), json!(info.id));
                    reply(backend.call("POST", "/api/v1/actions", Some(&Value::Object(fields).to_string())))
                }
                None => text(format!("{other} is not available. Start the server with a higher --allow level to enable more tools."), true),
            }
        }
    }
}

pub fn handle(line: &str, level: Access, backend: &dyn Backend, limiter: &mut Limiter) -> Option<String> {
    let message: Value = match serde_json::from_str(line) {
        Ok(message) => message,
        Err(_) => return Some(json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": "Parse error" } }).to_string()),
    };
    let id = message.get("id").cloned()?;
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    let outcome: Result<Value, (i64, String)> = match message.get("method").and_then(Value::as_str).unwrap_or("") {
        "initialize" => Ok(json!({
            "protocolVersion": params.get("protocolVersion").and_then(Value::as_str).unwrap_or(VERSION),
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "palto", "version": env!("CARGO_PKG_VERSION") },
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools(level) })),
        "resources/list" => Ok(json!({ "resources": [] })),
        "prompts/list" => Ok(json!({ "prompts": [] })),
        "tools/call" => {
            if limiter.allow(Instant::now()) {
                Ok(call(params.get("name").and_then(Value::as_str).unwrap_or(""), params.get("arguments").unwrap_or(&Value::Null), level, backend))
            } else {
                Ok(text("Too many calls this minute (the limit is 120). Wait a moment.".into(), true))
            }
        }
        other => Err((-32601, format!("{other} is not supported"))),
    };
    Some(match outcome {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err((code, message)) => json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }),
    }
    .to_string())
}

pub fn serve(connection: &Connection, level: Access) -> Result<(), String> {
    let mut limiter = Limiter::new();
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = handle(&line, level, connection, &mut limiter) {
            writeln!(out, "{reply}").and_then(|()| out.flush()).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct Fake(RefCell<Vec<(String, Option<String>)>>);

    impl Backend for Fake {
        fn call(&self, _: &str, path: &str, body: Option<&str>) -> Result<(u16, String), String> {
            self.0.borrow_mut().push((path.into(), body.map(str::to_string)));
            Ok((200, r#"{"ok":true}"#.into()))
        }
    }

    fn names(level: Access) -> Vec<String> {
        tools(level).iter().map(|t| t["name"].as_str().unwrap().to_string()).collect()
    }

    #[test]
    fn what_an_assistant_may_do_follows_the_chosen_level() {
        assert_eq!(names(Access::View), ["palto_state", "palto_log"]);
        let navigate = names(Access::Navigate);
        assert!(navigate.contains(&"palto_next".to_string()) && !navigate.contains(&"palto_black".to_string()));
        let operate = names(Access::Operate);
        assert!(operate.contains(&"palto_black".to_string()) && !operate.contains(&"palto_run_macro".to_string()));
        assert_eq!(level(&["--allow".into(), "navigate".into()]), Ok(Access::Navigate));
        assert_eq!(level(&[]), Ok(Access::View));
        assert!(level(&["--allow".into(), "all".into()]).is_err());
    }

    #[test]
    fn a_call_becomes_one_action_and_a_refused_tool_says_why() {
        let fake = Fake::default();
        let mut limiter = Limiter::new();
        let request = |method: &str, params: Value| json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }).to_string();
        let init = handle(&request("initialize", json!({ "protocolVersion": "2025-03-26" })), Access::Operate, &fake, &mut limiter).unwrap();
        assert!(init.contains("2025-03-26") && init.contains("\"palto\""));
        assert!(handle(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#, Access::Operate, &fake, &mut limiter).is_none(), "notifications get no reply");
        let done = handle(&request("tools/call", json!({ "name": "palto_black", "arguments": { "on": true } })), Access::Operate, &fake, &mut limiter).unwrap();
        assert!(done.contains("isError\":false"));
        assert_eq!(fake.0.borrow()[0].1.as_deref().map(|b| serde_json::from_str::<Value>(b).unwrap()), Some(json!({ "action": "black", "on": true })));
        let refused = handle(&request("tools/call", json!({ "name": "palto_black", "arguments": {} })), Access::View, &fake, &mut limiter).unwrap();
        assert!(refused.contains("isError\":true") && refused.contains("--allow"));
        assert_eq!(fake.0.borrow().len(), 1, "a refused tool never reaches PALTO");
        let unknown = handle(&request("nonsense", Value::Null), Access::View, &fake, &mut limiter).unwrap();
        assert!(unknown.contains("-32601"));
    }

    #[test]
    fn more_than_120_calls_a_minute_are_refused() {
        let mut limiter = Limiter::new();
        let now = Instant::now();
        assert!((0..CALLS_PER_MINUTE).all(|_| limiter.allow(now)));
        assert!(!limiter.allow(now));
        assert!(limiter.allow(now + Duration::from_secs(61)));
    }
}
