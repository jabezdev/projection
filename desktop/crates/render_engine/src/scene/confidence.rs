use crate::paint::Rgba;

use super::MediaLayer;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ConfidenceGroup {
    pub key: String,
    pub item: String,
    pub code: String,
    pub title: String,
    pub color: Rgba,
    pub lines: Vec<String>,
    pub media: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConfidenceStyle {
    pub font: String,
    pub line_height: f32,
    pub weight: u16,
    pub caps: bool,
    pub focus: f32,
    pub titles: bool,
    pub clock: bool,
    pub clock_24h: bool,
    pub tape: bool,
    pub timer_warn_ms: i64,
}

impl Default for ConfidenceStyle {
    fn default() -> Self {
        Self { font: "Geist".into(), line_height: 1.35, weight: 600, caps: false, focus: 0.35, titles: true, clock: true, clock_24h: true, tape: true, timer_warn_ms: 120_000 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StageClock {
    pub remaining_ms: i64,
    pub ends_at_ms: Option<i64>,
    pub up: bool,
    pub to_time: bool,
}

impl StageClock {
    pub fn remaining(&self, now_ms: i64) -> i64 {
        match (self.up, self.ends_at_ms) {
            (true, Some(start)) => self.remaining_ms + (now_ms - start).max(0),
            (false, Some(end)) => end - now_ms,
            _ => self.remaining_ms,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StageOverlay {
    pub message: String,
    pub timer: Option<StageClock>,
}

impl StageOverlay {
    pub fn is_empty(&self) -> bool {
        self.message.is_empty() && self.timer.is_none()
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ConfidenceScene {
    pub groups: Vec<ConfidenceGroup>,
    pub active: Option<(usize, usize)>,
    pub size: f32,
    pub media: Option<MediaLayer>,
    pub transition_ms: f32,
    pub style: ConfidenceStyle,
    pub stage: StageOverlay,
    pub layout: Option<super::MotionSceneInput>,
}
