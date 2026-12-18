use crate::paint::Rgba;

use super::{Fit, MediaSource};

#[derive(Debug, Clone, PartialEq)]
pub struct LogoStyle {
    pub background: Rgba,
    pub fit: Fit,
    pub scale: f32,
    pub standby_text: String,
}

impl Default for LogoStyle {
    fn default() -> Self {
        Self {
            background: [0.0, 0.0, 0.0, 1.0],
            fit: Fit::Contain,
            scale: 1.0,
            standby_text: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AudienceMessageStyle {
    #[default]
    Banner,
    Ticker,
    Corner,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AudienceMessagePosition {
    #[default]
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AudienceMessageLayer {
    pub text: String,
    pub style: AudienceMessageStyle,
    pub position: AudienceMessagePosition,
    pub background: Rgba,
    pub color: Rgba,
    pub accent: Rgba,
    pub started_at_ms: i64,
    pub ticker_speed: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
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

#[derive(Debug, Clone, PartialEq)]
pub enum PropLayerKind {
    Image { source: MediaSource, scale: f32, opacity: f32 },
    Clock { format_24h: bool, show_seconds: bool, label: String },
    Countdown { label: String, remaining_ms: i64, ends_at_ms: Option<i64> },
    TextBanner { text: String, subtext: String },
    Ticker { text: String, speed: f32, started_at_ms: i64 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct PropLayer {
    pub id: String,
    pub kind: PropLayerKind,
    pub anchor: OverlayAnchor,
    pub margin_x: f32,
    pub margin_y: f32,
    pub background: Rgba,
    pub color: Rgba,
    pub accent: Rgba,
    pub font_size_pct: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AnnouncementMode {
    #[default]
    Fullscreen,
    Banner,
    CornerCard,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AnnouncementLayer {
    pub mode: AnnouncementMode,
    pub title: String,
    pub body: String,
    pub image: Option<MediaSource>,
    pub slide_index: usize,
    pub slide_count: usize,
    pub background: Rgba,
    pub color: Rgba,
    pub accent: Rgba,
}
