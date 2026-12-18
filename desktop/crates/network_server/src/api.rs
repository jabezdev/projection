use std::net::SocketAddr;
use std::time::Instant;

use protocol::{Access, Action, Origin, StateDigest};
use serde_json::{json, Map, Value};
use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;

use crate::client::local_origin;
use crate::guard::Refusal;
use crate::http::{json_error, respond, Request, MAX_BODY, READ_TIMEOUT};
use crate::{now_ms, Shared};

pub const PREFIX: &str = "/api/v1";
const DEFAULT_LOG: usize = 100;

#[derive(Debug)]
struct Reply {
    status: &'static str,
    body: Vec<u8>,
}

fn reply(status: &'static str, body: Value) -> Reply {
    Reply { status, body: body.to_string().into_bytes() }
}

fn refuse(status: &'static str, message: &str) -> Reply {
    Reply { status, body: json_error(message) }
}

fn token_of(request: &Request) -> Option<&str> {
    let bearer = request.header("authorization").and_then(|value| value.strip_prefix("Bearer ").or_else(|| value.strip_prefix("bearer ")));
    bearer.map(str::trim).or_else(|| request.param("token"))
}

fn authenticate(request: &Request, peer: SocketAddr, shared: &Shared) -> Result<(Origin, bool), Reply> {
    if let Some(token) = token_of(request) {
        return match shared.pairing.authorize(token, now_ms()) {
            Some(device) => Ok((Origin::device(format!("API {}", device.name), device.role), true)),
            None => {
                shared.guard.failed(peer.ip(), Instant::now());
                Err(refuse("401 Unauthorized", "That token is not known. Make a new one in PALTO under Settings, Remote."))
            }
        };
    }
    if peer.ip().is_loopback() && local_origin(request.header("origin")) {
        return Ok((Origin::local("REST"), false));
    }
    Err(refuse("401 Unauthorized", "Send a token as Authorization: Bearer <token>. Make one in PALTO under Settings, Remote."))
}

fn need(origin: &Origin, access: Access) -> Result<(), Reply> {
    if origin.role.allows(access) {
        return Ok(());
    }
    Err(refuse("403 Forbidden", &format!("This token is a {}, so it cannot do that. Make a token with a higher role in PALTO under Settings, Remote.", origin.role.label())))
}

fn query_args(request: &Request, id: &str) -> Result<(String, Vec<Value>), Reply> {
    let info = protocol::action_catalog().into_iter().find(|info| info.id == id).ok_or_else(|| refuse("404 Not Found", &format!("{id} is not an action")))?;
    let name = match request.param("on") {
        Some("true" | "1" | "on") if info.stateful => format!("{id}/on"),
        Some("false" | "0" | "off") if info.stateful => format!("{id}/off"),
        _ => id.to_string(),
    };
    let args = info.params.iter().map(|param| request.param(param.name).map(|value| Value::String(percent_decode(value))).unwrap_or(Value::Null)).collect::<Vec<_>>();
    let missing = info.params.iter().zip(&args).find(|(_, value)| value.is_null());
    match missing {
        Some((param, _)) => Err(refuse("400 Bad Request", &format!("{id} needs {}", param.name.replace('_', " ")))),
        None => Ok((name, args)),
    }
}

pub(crate) fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'+' => out.push(b' '),
            b'%' if bytes.get(at + 1..at + 3).is_some_and(|hex| hex.iter().all(u8::is_ascii_hexdigit)) => {
                out.push(u8::from_str_radix(std::str::from_utf8(&bytes[at + 1..at + 3]).unwrap_or("20"), 16).unwrap_or(b' '));
                at += 2;
            }
            other => out.push(other),
        }
        at += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn run(shared: &Shared, action: Action, origin: &Origin) -> Reply {
    if let Err(denied) = need(origin, action.info().access) {
        return denied;
    }
    match shared.host.act(action, origin) {
        Ok(changed) => reply("200 OK", json!({ "ok": true, "changed": changed })),
        Err(message) => refuse("409 Conflict", &message),
    }
}

fn action_from_body(id: &str, body: &[u8]) -> Result<Action, Reply> {
    let mut fields = match body.iter().all(u8::is_ascii_whitespace) {
        true => Map::new(),
        false => match serde_json::from_slice::<Value>(body) {
            Ok(Value::Object(fields)) => fields,
            _ => return Err(refuse("400 Bad Request", "Send the values as a JSON object, for example {\"on\": true}")),
        },
    };
    fields.insert("action".into(), json!(id));
    serde_json::from_value(Value::Object(fields)).map_err(|e| refuse("400 Bad Request", &format!("That is not a valid {id} action: {e}")))
}

fn route(request: &Request, body: &[u8], origin: &Origin, by_token: bool, shared: &Shared) -> Result<Reply, Reply> {
    let rest = request.path.strip_prefix(PREFIX).unwrap_or("").trim_end_matches('/');
    let method = request.method.as_str();
    match (method, rest) {
        ("GET", "/state") => {
            need(origin, Access::View)?;
            Ok(reply("200 OK", json!(StateDigest::of(&shared.host.snapshot(), now_ms()))))
        }
        ("GET", "/actions") => {
            need(origin, Access::View)?;
            Ok(reply("200 OK", json!(protocol::action_catalog())))
        }
        ("GET", "/log") => {
            need(origin, Access::Operate)?;
            let limit = request.param("limit").and_then(|v| v.parse().ok()).unwrap_or(DEFAULT_LOG);
            Ok(reply("200 OK", shared.host.log(limit.min(750))))
        }
        ("POST", "/actions") => {
            let action = serde_json::from_slice::<Action>(body).map_err(|e| refuse("400 Bad Request", &format!("That is not an action: {e}. See GET {PREFIX}/actions.")))?;
            Ok(run(shared, action, origin))
        }
        ("POST", path) if path.starts_with("/actions/") => Ok(run(shared, action_from_body(&path["/actions/".len()..], body)?, origin)),
        ("GET", path) if path.starts_with("/do/") => {
            if !by_token {
                return Err(refuse("403 Forbidden", "Running an action with GET needs a token, so other web pages cannot press buttons. Add ?token=... or use POST."));
            }
            let (name, args) = query_args(request, &path["/do/".len()..])?;
            let action = Action::from_parts(&name, &args).map_err(|e| refuse("400 Bad Request", &e))?;
            Ok(run(shared, action, origin))
        }
        ("GET" | "POST", _) => Err(refuse("404 Not Found", &format!("There is no {} here. Start with GET {PREFIX}/actions.", request.path))),
        _ => Err(refuse("405 Method Not Allowed", "Use GET or POST")),
    }
}

async fn read_body(stream: &mut TcpStream, request: &Request) -> Result<Result<Vec<u8>, Reply>, anyhow::Error> {
    let mut head = vec![0u8; request.head_len];
    tokio::time::timeout(READ_TIMEOUT, stream.read_exact(&mut head)).await??;
    let length: usize = request.header("content-length").and_then(|v| v.parse().ok()).unwrap_or(0);
    if length > MAX_BODY {
        return Ok(Err(refuse("413 Payload Too Large", "Request too large")));
    }
    let mut body = vec![0u8; length];
    tokio::time::timeout(READ_TIMEOUT, stream.read_exact(&mut body)).await??;
    Ok(Ok(body))
}

fn json_type_ok(request: &Request) -> bool {
    request.method != "POST" || request.header("content-type").is_some_and(|value| value.to_ascii_lowercase().starts_with("application/json"))
}

pub(crate) async fn serve(mut stream: TcpStream, peer: SocketAddr, request: Request, shared: &Shared) -> anyhow::Result<()> {
    let outcome = async {
        match shared.guard.admit(peer.ip(), Instant::now()) {
            Err(Refusal::Locked) => return Err(refuse("429 Too Many Requests", "Too many wrong tokens from this computer. Try again in 15 minutes.")),
            Err(Refusal::Slow) => return Err(refuse("429 Too Many Requests", "Too many requests; slow down")),
            Ok(()) => {}
        }
        let body = match read_body(&mut stream, &request).await {
            Ok(Ok(body)) => body,
            Ok(Err(refused)) => return Err(refused),
            Err(e) => return Err(refuse("400 Bad Request", &e.to_string())),
        };
        let (origin, by_token) = authenticate(&request, peer, shared)?;
        if !json_type_ok(&request) {
            return Err(refuse("415 Unsupported Media Type", "Send Content-Type: application/json"));
        }
        route(&request, &body, &origin, by_token, shared)
    }
    .await;
    let reply = outcome.unwrap_or_else(|refused| refused);
    respond(&mut stream, reply.status, "application/json", &reply.body).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(method: &str, target: &str, headers: &[(&str, &str)]) -> Request {
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        Request { method: method.into(), path: path.into(), query: query.into(), headers: headers.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect(), head_len: 0 }
    }

    #[test]
    fn a_token_comes_from_the_header_or_the_address() {
        assert_eq!(token_of(&request("GET", "/api/v1/state", &[("Authorization", "Bearer abc")])), Some("abc"));
        assert_eq!(token_of(&request("GET", "/api/v1/do/next?token=xyz", &[])), Some("xyz"));
        assert_eq!(token_of(&request("GET", "/api/v1/state", &[])), None);
    }

    #[test]
    fn a_get_link_carries_the_values_an_action_needs() {
        let (name, args) = query_args(&request("GET", "/api/v1/do/black?on=true&token=t", &[]), "black").unwrap();
        assert_eq!((name.as_str(), args.len()), ("black/on", 0));
        let (name, args) = query_args(&request("GET", "/x?seconds=300", &[]), "timer_start").unwrap();
        assert_eq!(Action::from_parts(&name, &args).unwrap(), Action::TimerStart { seconds: 300 });
        assert!(query_args(&request("GET", "/x", &[]), "timer_start").is_err());
        let (name, args) = query_args(&request("GET", "/x?text=Wrap%20up+now", &[]), "stage_message").unwrap();
        assert_eq!(Action::from_parts(&name, &args).unwrap(), Action::StageMessage { text: "Wrap up now".into() });
    }

    #[test]
    fn a_body_fills_in_the_action_named_by_the_address() {
        assert_eq!(action_from_body("black", br#"{"on":true}"#).ok(), Some(Action::Black { on: Some(true) }));
        assert_eq!(action_from_body("next", b"").ok(), Some(Action::Next));
        assert!(action_from_body("timer_start", b"{}").is_err());
        assert!(action_from_body("next", b"[1]").is_err());
    }

    #[test]
    fn roles_gate_actions() {
        let viewer = Origin::device("API t", protocol::Role::Viewer);
        assert!(need(&viewer, Access::View).is_ok());
        assert!(need(&viewer, Access::Navigate).is_err());
        assert!(need(&Origin::device("API t", protocol::Role::Presenter), Access::Navigate).is_ok());
        assert!(need(&Origin::local("REST"), Access::Operate).is_ok());
    }

    #[test]
    fn only_json_posts_are_accepted() {
        assert!(json_type_ok(&request("POST", "/", &[("Content-Type", "application/json; charset=utf-8")])));
        assert!(!json_type_ok(&request("POST", "/", &[("Content-Type", "text/plain")])));
        assert!(!json_type_ok(&request("POST", "/", &[])));
        assert!(json_type_ok(&request("GET", "/", &[])));
    }
}
