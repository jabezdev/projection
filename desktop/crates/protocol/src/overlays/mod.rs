mod announcements;
mod messages;
mod props;
mod validate;

pub use announcements::*;
pub use messages::*;
pub use props::*;

use serde::{Deserialize, Serialize};

use crate::{BackgroundFit, OutputDef, OutputKind};

pub const OVERLAYS_VERSION: u32 = 1;
pub const MAX_TEMPLATES: usize = 32;
pub const MAX_HISTORY: usize = 15;
pub const MAX_PROPS: usize = 32;
pub const MAX_ANNOUNCEMENT_LOOPS: usize = 16;
pub const MAX_ANNOUNCEMENT_SLIDES: usize = 64;
pub const MAX_AUDIENCE_QUEUE: usize = 20;
pub const MAX_ACTIVE_PROPS: usize = 16;
pub const MAX_ACTIVE_ANNOUNCEMENTS: usize = 4;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(tag = "mode", content = "outputs", rename_all = "snake_case")]
pub enum OverlayTargets {
    #[default]
    AudienceOnly,
    AllAudience,
    AllOutputs,
    Selected(Vec<String>),
}

impl OverlayTargets {
    pub fn matches(&self, output: &OutputDef) -> bool {
        match self {
            OverlayTargets::AudienceOnly => output.kind == OutputKind::Audience,
            OverlayTargets::AllAudience => output.kind.shows_slides(),
            OverlayTargets::AllOutputs => true,
            OverlayTargets::Selected(ids) => ids.iter().any(|id| id == &output.id),
        }
    }

    pub fn includes_id(&self, id: &str, kind: OutputKind) -> bool {
        match self {
            OverlayTargets::AudienceOnly => kind == OutputKind::Audience,
            OverlayTargets::AllAudience => kind.shows_slides(),
            OverlayTargets::AllOutputs => true,
            OverlayTargets::Selected(ids) => ids.iter().any(|entry| entry == id),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum OverlayAnchor {
    TopLeft,
    TopCenter,
    #[default]
    TopRight,
    Center,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct LogoSettings {
    pub background_color: String,
    pub fit: BackgroundFit,
    pub scale_pct: f64,
    pub standby_text: String,
    pub show_when_idle: bool,
    pub watermark_enabled: bool,
    pub watermark_anchor: OverlayAnchor,
    pub watermark_scale_pct: f64,
    pub watermark_opacity: f64,
}

impl Default for LogoSettings {
    fn default() -> Self {
        Self {
            background_color: "#000000".into(),
            fit: BackgroundFit::Contain,
            scale_pct: 75.0,
            standby_text: String::new(),
            show_when_idle: false,
            watermark_enabled: false,
            watermark_anchor: OverlayAnchor::BottomRight,
            watermark_scale_pct: 12.0,
            watermark_opacity: 70.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct SignageSettings {
    pub enabled: bool,
    pub loop_id: Option<String>,
    pub title: String,
    pub tagline: String,
    pub show_clock: bool,
    pub clock_24h: bool,
    pub show_logo: bool,
    pub show_live_status: bool,
    pub mirror_live: bool,
    pub show_alerts: bool,
}

impl Default for SignageSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            loop_id: Some("loop-preservice".into()),
            title: "Welcome".into(),
            tagline: String::new(),
            show_clock: true,
            clock_24h: false,
            show_logo: true,
            show_live_status: true,
            mirror_live: false,
            show_alerts: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct OverlaysConfig {
    pub version: u32,
    pub templates: Vec<MessageTemplate>,
    pub history: Vec<MessageHistoryEntry>,
    pub props: Vec<PropDef>,
    pub announcements: Vec<AnnouncementLoop>,
    pub logo: LogoSettings,
    pub signage: SignageSettings,
}

impl Default for OverlaysConfig {
    fn default() -> Self {
        Self {
            version: OVERLAYS_VERSION,
            templates: default_templates(),
            history: Vec::new(),
            props: default_props(),
            announcements: default_announcements(),
            logo: LogoSettings::default(),
            signage: SignageSettings::default(),
        }
    }
}

impl OverlaysConfig {
    pub fn record_history(&mut self, entry: MessageHistoryEntry) {
        self.history.retain(|item| !(item.text == entry.text && item.style == entry.style && item.position == entry.position));
        self.history.insert(0, entry);
        self.history.truncate(MAX_HISTORY);
    }

    pub fn repaired(mut self) -> Self {
        self.version = OVERLAYS_VERSION;
        self.templates.truncate(MAX_TEMPLATES);
        self.history.truncate(MAX_HISTORY);
        self.props.truncate(MAX_PROPS);
        self.announcements.truncate(MAX_ANNOUNCEMENT_LOOPS);
        for loop_def in &mut self.announcements {
            loop_def.slides.truncate(MAX_ANNOUNCEMENT_SLIDES);
        }
        self
    }
}

#[cfg(test)]
mod tests;
