use serde_json::{json, Value};

pub const RPC_VERSION: u32 = 1;
pub const SUBSCRIPTIONS: u32 = 4 | 64;

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Scene(String),
    Stream(bool),
    Record(bool),
    SceneList,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Incoming {
    Hello { challenge: Option<(String, String)> },
    Identified,
    Event(Event),
    Response { id: String, ok: bool, comment: String, data: Value },
    Other,
}

pub fn parse(text: &str) -> Incoming {
    let Ok(message) = serde_json::from_str::<Value>(text) else { return Incoming::Other };
    let data = &message["d"];
    match message["op"].as_u64() {
        Some(0) => {
            let auth = &data["authentication"];
            let challenge = auth["challenge"].as_str().zip(auth["salt"].as_str()).map(|(c, s)| (c.to_string(), s.to_string()));
            Incoming::Hello { challenge }
        }
        Some(2) => Incoming::Identified,
        Some(5) => event(data).map(Incoming::Event).unwrap_or(Incoming::Other),
        Some(7) => Incoming::Response {
            id: data["requestId"].as_str().unwrap_or_default().to_string(),
            ok: data["requestStatus"]["result"].as_bool().unwrap_or(false),
            comment: data["requestStatus"]["comment"].as_str().unwrap_or_default().to_string(),
            data: data["responseData"].clone(),
        },
        _ => Incoming::Other,
    }
}

fn event(data: &Value) -> Option<Event> {
    let body = &data["eventData"];
    match data["eventType"].as_str()? {
        "CurrentProgramSceneChanged" => Some(Event::Scene(body["sceneName"].as_str()?.to_string())),
        "StreamStateChanged" => Some(Event::Stream(body["outputActive"].as_bool()?)),
        "RecordStateChanged" => Some(Event::Record(body["outputActive"].as_bool()?)),
        "SceneListChanged" | "SceneCreated" | "SceneRemoved" | "SceneNameChanged" => Some(Event::SceneList),
        _ => None,
    }
}

pub fn identify(authentication: Option<String>) -> String {
    let mut body = json!({ "rpcVersion": RPC_VERSION, "eventSubscriptions": SUBSCRIPTIONS });
    if let Some(answer) = authentication {
        body["authentication"] = Value::String(answer);
    }
    json!({ "op": 1, "d": body }).to_string()
}

pub fn request(kind: &str, id: &str, data: Value) -> String {
    json!({ "op": 6, "d": { "requestType": kind, "requestId": id, "requestData": data } }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hello_carries_a_challenge_only_when_a_password_is_set() {
        let open = parse(r#"{"op":0,"d":{"obsWebSocketVersion":"5.5.0","rpcVersion":1}}"#);
        assert_eq!(open, Incoming::Hello { challenge: None });
        let locked = parse(r#"{"op":0,"d":{"rpcVersion":1,"authentication":{"challenge":"c","salt":"s"}}}"#);
        assert_eq!(locked, Incoming::Hello { challenge: Some(("c".into(), "s".into())) });
    }

    #[test]
    fn events_and_responses_are_understood() {
        let scene = parse(r#"{"op":5,"d":{"eventType":"CurrentProgramSceneChanged","eventData":{"sceneName":"Lyrics"}}}"#);
        assert_eq!(scene, Incoming::Event(Event::Scene("Lyrics".into())));
        let stream = parse(r#"{"op":5,"d":{"eventType":"StreamStateChanged","eventData":{"outputActive":true,"outputState":"OBS_WEBSOCKET_OUTPUT_STARTED"}}}"#);
        assert_eq!(stream, Incoming::Event(Event::Stream(true)));
        let failed = parse(r#"{"op":7,"d":{"requestType":"SetCurrentProgramScene","requestId":"7","requestStatus":{"result":false,"code":600,"comment":"No scene was found"}}}"#);
        assert!(matches!(failed, Incoming::Response { ok: false, ref comment, .. } if comment == "No scene was found"));
        assert_eq!(parse("not json"), Incoming::Other);
    }

    #[test]
    fn identify_subscribes_to_scenes_and_outputs() {
        let sent: Value = serde_json::from_str(&identify(Some("answer".into()))).unwrap();
        assert_eq!(sent["d"]["eventSubscriptions"], 68);
        assert_eq!(sent["d"]["authentication"], "answer");
        let open: Value = serde_json::from_str(&identify(None)).unwrap();
        assert!(open["d"].get("authentication").is_none());
    }
}
