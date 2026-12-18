use serde::Serialize;
use serde_json::{json, Value};

use crate::link::Health;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct ObsStatus {
    pub health: Health,
    pub scenes: Vec<String>,
    pub scene: Option<String>,
    pub streaming: bool,
    pub recording: bool,
    pub problem: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObsCommand {
    Scene(String),
    StartStream,
    StopStream,
    StartRecording,
    StopRecording,
}

impl ObsCommand {
    pub fn request(&self) -> (&'static str, Value) {
        match self {
            ObsCommand::Scene(name) => ("SetCurrentProgramScene", json!({ "sceneName": name })),
            ObsCommand::StartStream => ("StartStream", Value::Null),
            ObsCommand::StopStream => ("StopStream", Value::Null),
            ObsCommand::StartRecording => ("StartRecord", Value::Null),
            ObsCommand::StopRecording => ("StopRecord", Value::Null),
        }
    }

    pub fn describe(&self) -> String {
        match self {
            ObsCommand::Scene(name) => format!("switch to the scene {name}"),
            ObsCommand::StartStream => "start the stream".into(),
            ObsCommand::StopStream => "stop the stream".into(),
            ObsCommand::StartRecording => "start recording".into(),
            ObsCommand::StopRecording => "stop recording".into(),
        }
    }
}

pub fn scene_names(data: &Value) -> Vec<String> {
    let mut scenes: Vec<(i64, String)> = data["scenes"]
        .as_array()
        .map(|list| list.iter().filter_map(|s| Some((s["sceneIndex"].as_i64().unwrap_or(0), s["sceneName"].as_str()?.to_string()))).collect())
        .unwrap_or_default();
    scenes.sort_by_key(|(index, _)| std::cmp::Reverse(*index));
    scenes.into_iter().map(|(_, name)| name).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenes_come_back_in_the_order_obs_shows_them() {
        let data = json!({ "scenes": [{ "sceneName": "Last", "sceneIndex": 0 }, { "sceneName": "First", "sceneIndex": 2 }, { "sceneName": "Middle", "sceneIndex": 1 }] });
        assert_eq!(scene_names(&data), ["First", "Middle", "Last"]);
        assert!(scene_names(&Value::Null).is_empty());
    }

    #[test]
    fn commands_name_obs_requests() {
        assert_eq!(ObsCommand::Scene("Lyrics".into()).request(), ("SetCurrentProgramScene", json!({ "sceneName": "Lyrics" })));
        assert_eq!(ObsCommand::StartRecording.request().0, "StartRecord");
    }
}
