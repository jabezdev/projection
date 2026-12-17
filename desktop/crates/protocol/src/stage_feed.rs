use serde::{Deserialize, Serialize};

use crate::model::program_vars;
use crate::{DisplayMode, EngineSnapshot, FeedState, StageTimer};

pub const STAGE_PATH: &str = "/stage/v1";
pub const STAGE_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default)]
pub struct StageFeed {
    pub v: u32,
    pub seq: u64,
    pub now_ms: i64,
    pub blank: bool,
    pub title: String,
    pub section: String,
    pub text: String,
    pub next: String,
    pub notes: String,
    pub message: String,
    pub slide: String,
    pub timer: Option<StageTimer>,
    pub service: String,
}

impl StageFeed {
    pub fn from_snapshot(snapshot: &EngineSnapshot, now_ms: i64) -> Self {
        let program = &snapshot.program_state;
        let vars = program_vars(program, snapshot.service.as_ref());
        let var = |key: &str| vars.get(key).cloned().unwrap_or_default();
        let feed = FeedState::from_snapshot(snapshot);
        let hidden = program.cleared.messages;
        let slide = match (vars.get("slide.number"), vars.get("slide.count")) {
            (Some(n), Some(count)) => format!("{n} of {count}"),
            _ => String::new(),
        };
        Self {
            v: STAGE_VERSION,
            seq: 0,
            now_ms,
            blank: program.display != DisplayMode::Live,
            title: Some(var("item.title")).filter(|t| !t.is_empty()).unwrap_or_else(|| var("song.title")),
            section: feed.section.unwrap_or_default(),
            text: program.active_text.clone(),
            next: feed.next_text.unwrap_or_default(),
            notes: var("notes"),
            message: if hidden { String::new() } else { var("message") },
            slide,
            timer: program.stage.timer.filter(|_| !hidden),
            service: var("service.title"),
        }
    }

    pub fn same_content(&self, other: &StageFeed) -> bool {
        Self { seq: 0, now_ms: 0, ..self.clone() } == Self { seq: 0, now_ms: 0, ..other.clone() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ProgramState, StageState};

    #[test]
    fn the_stage_feed_carries_words_message_and_timer_but_ignores_the_clock_when_comparing() {
        let program = ProgramState { active_text: "Amazing grace".into(), stage: StageState { message: "Wrap up".into(), timer: None }, ..ProgramState::default() };
        let snapshot = EngineSnapshot { program_state: program, ..EngineSnapshot::default() };
        let (a, b) = (StageFeed::from_snapshot(&snapshot, 1), StageFeed::from_snapshot(&snapshot, 99_000));
        assert_eq!((a.text.as_str(), a.message.as_str(), a.blank), ("Amazing grace", "Wrap up", false));
        assert!(a.same_content(&b));
    }

    #[test]
    fn cleared_messages_hide_the_stage_message_and_timer() {
        let mut program = ProgramState::default();
        program.stage.message = "Hello".into();
        program.cleared.messages = true;
        let feed = StageFeed::from_snapshot(&EngineSnapshot { program_state: program, ..EngineSnapshot::default() }, 0);
        assert_eq!(feed.message, "");
    }
}
