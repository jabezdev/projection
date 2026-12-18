use serde::{Deserialize, Serialize};

use super::{OverlayAnchor, OverlayTargets};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PropKind {
    LogoBadge {
        #[serde(default)]
        path: String,
        #[serde(default = "default_scale")]
        scale_pct: f64,
        #[serde(default = "default_opacity")]
        opacity: f64,
    },
    Clock {
        #[serde(default)]
        format_24h: bool,
        #[serde(default)]
        show_seconds: bool,
        #[serde(default)]
        label: String,
    },
    Countdown {
        #[serde(default)]
        label: String,
    },
    TextBanner {
        #[serde(default)]
        text: String,
        #[serde(default)]
        subtext: String,
    },
    Ticker {
        #[serde(default)]
        text: String,
        #[serde(default = "default_speed")]
        speed: u32,
    },
    Image {
        #[serde(default)]
        path: String,
        #[serde(default = "default_image_scale")]
        scale_pct: f64,
        #[serde(default = "default_opacity")]
        opacity: f64,
    },
}

fn default_scale() -> f64 {
    12.0
}

fn default_image_scale() -> f64 {
    24.0
}

fn default_opacity() -> f64 {
    90.0
}

fn default_speed() -> u32 {
    110
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct PropStyle {
    pub background: String,
    pub background_opacity: f64,
    pub color: String,
    pub accent: String,
    pub font_size_pct: f64,
}

impl Default for PropStyle {
    fn default() -> Self {
        Self {
            background: "#121316".into(),
            background_opacity: 84.0,
            color: "#ffffff".into(),
            accent: "#f4b942".into(),
            font_size_pct: 2.6,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct PropDef {
    pub id: String,
    pub name: String,
    pub content: PropKind,
    pub anchor: OverlayAnchor,
    pub margin_x: f64,
    pub margin_y: f64,
    pub style: PropStyle,
    pub locked: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_clear_secs: Option<u32>,
    pub targets: OverlayTargets,
}

impl Default for PropDef {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            content: PropKind::TextBanner { text: String::new(), subtext: String::new() },
            anchor: OverlayAnchor::BottomRight,
            margin_x: 3.0,
            margin_y: 4.0,
            style: PropStyle::default(),
            locked: false,
            auto_clear_secs: None,
            targets: OverlayTargets::AllAudience,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActiveProp {
    pub prop_id: String,
    #[serde(default)]
    pub locked: bool,
    pub started_at_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at_ms: Option<i64>,
}

pub fn default_props() -> Vec<PropDef> {
    vec![
        PropDef {
            id: "prop-logo-bug".into(),
            name: "Church logo bug".into(),
            content: PropKind::LogoBadge { path: String::new(), scale_pct: 11.0, opacity: 75.0 },
            anchor: OverlayAnchor::BottomRight,
            margin_x: 2.5,
            margin_y: 3.0,
            style: PropStyle::default(),
            locked: true,
            auto_clear_secs: None,
            targets: OverlayTargets::AllAudience,
        },
        PropDef {
            id: "prop-clock".into(),
            name: "Corner clock".into(),
            content: PropKind::Clock { format_24h: false, show_seconds: false, label: String::new() },
            anchor: OverlayAnchor::TopRight,
            margin_x: 2.5,
            margin_y: 3.0,
            style: PropStyle { font_size_pct: 2.4, ..PropStyle::default() },
            locked: true,
            auto_clear_secs: None,
            targets: OverlayTargets::AudienceOnly,
        },
        PropDef {
            id: "prop-countdown".into(),
            name: "Service countdown".into(),
            content: PropKind::Countdown { label: "Starting soon".into() },
            anchor: OverlayAnchor::BottomCenter,
            margin_x: 3.0,
            margin_y: 5.0,
            style: PropStyle { font_size_pct: 3.2, ..PropStyle::default() },
            locked: false,
            auto_clear_secs: None,
            targets: OverlayTargets::AudienceOnly,
        },
        PropDef {
            id: "prop-welcome-strap".into(),
            name: "Guest Wi-Fi".into(),
            content: PropKind::TextBanner { text: "Welcome to Sunday Service".into(), subtext: "Guest Wi-Fi available in the foyer".into() },
            anchor: OverlayAnchor::BottomLeft,
            margin_x: 3.0,
            margin_y: 4.5,
            style: PropStyle::default(),
            locked: false,
            auto_clear_secs: Some(20),
            targets: OverlayTargets::AudienceOnly,
        },
    ]
}
