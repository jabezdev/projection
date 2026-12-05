use crate::paint::Rgba;

use super::MediaLayer;

#[derive(Debug, Clone, PartialEq)]
pub struct ConfidenceGroup {
    pub key: String,
    pub code: String,
    pub title: String,
    pub color: Rgba,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConfidenceStyle {
    pub font: String,
    pub line_height: f32,
    pub caps: bool,
    pub clock: bool,
    pub tape: bool,
}

impl Default for ConfidenceStyle {
    fn default() -> Self {
        Self { font: "Geist".into(), line_height: 1.35, caps: false, clock: true, tape: true }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StageClock {
    pub remaining_ms: i64,
    pub ends_at_ms: Option<i64>,
}

impl StageClock {
    pub fn remaining(&self, now_ms: i64) -> i64 {
        self.ends_at_ms.map_or(self.remaining_ms, |end| end - now_ms)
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
}
