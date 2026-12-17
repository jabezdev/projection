use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum BuildKind {
    #[default]
    Fade,
    SlideUp,
    SlideDown,
    SlideLeft,
    SlideRight,
    Zoom,
    Lines,
}

impl BuildKind {
    pub fn only_text(self) -> bool {
        self == BuildKind::Lines
    }
}

fn default_ms() -> u32 {
    400
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Build {
    pub kind: BuildKind,
    #[serde(default)]
    pub delay_ms: u32,
    #[serde(default = "default_ms")]
    pub ms: u32,
}

impl Build {
    pub fn new(kind: BuildKind, delay_ms: u32, ms: u32) -> Self {
        Self { kind, delay_ms, ms }
    }

    pub fn end_secs(&self) -> f32 {
        (self.delay_ms + self.ms) as f32 / 1000.0
    }
}
