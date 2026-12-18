use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::OverlayTargets;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum MessageStyle {
    #[default]
    Banner,
    Ticker,
    Corner,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum MessagePosition {
    #[default]
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum MessageSeverity {
    #[default]
    Normal,
    Notice,
    Urgent,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct MessageTemplate {
    pub id: String,
    pub name: String,
    pub template: String,
    pub style: MessageStyle,
    pub position: MessagePosition,
    pub severity: MessageSeverity,
    pub duration_secs: u32,
    pub ticker_passes: u32,
    pub ticker_speed: u32,
    pub targets: OverlayTargets,
}

impl Default for MessageTemplate {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            template: "{message}".into(),
            style: MessageStyle::Banner,
            position: MessagePosition::Top,
            severity: MessageSeverity::Normal,
            duration_secs: 30,
            ticker_passes: 3,
            ticker_speed: 120,
            targets: OverlayTargets::AudienceOnly,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct MessageHistoryEntry {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
    pub style: MessageStyle,
    pub position: MessagePosition,
    pub severity: MessageSeverity,
    pub duration_secs: u32,
    pub ticker_passes: u32,
    pub ticker_speed: u32,
    pub targets: OverlayTargets,
    pub sent_at_ms: i64,
}

impl Default for MessageHistoryEntry {
    fn default() -> Self {
        Self {
            text: String::new(),
            template_id: None,
            style: MessageStyle::Banner,
            position: MessagePosition::Top,
            severity: MessageSeverity::Normal,
            duration_secs: 30,
            ticker_passes: 3,
            ticker_speed: 120,
            targets: OverlayTargets::AudienceOnly,
            sent_at_ms: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AudienceMessageRequest {
    pub id: String,
    pub text: String,
    pub style: MessageStyle,
    pub position: MessagePosition,
    pub severity: MessageSeverity,
    pub duration_ms: u64,
    pub ticker_passes: u32,
    pub ticker_speed: u32,
    pub targets: OverlayTargets,
}

impl Default for AudienceMessageRequest {
    fn default() -> Self {
        Self {
            id: String::new(),
            text: String::new(),
            style: MessageStyle::Banner,
            position: MessagePosition::Top,
            severity: MessageSeverity::Normal,
            duration_ms: 30_000,
            ticker_passes: 3,
            ticker_speed: 120,
            targets: OverlayTargets::AudienceOnly,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActiveAudienceMessage {
    pub id: String,
    pub text: String,
    pub style: MessageStyle,
    pub position: MessagePosition,
    pub severity: MessageSeverity,
    pub started_at_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at_ms: Option<i64>,
    #[serde(default)]
    pub ticker_passes: u32,
    #[serde(default = "default_ticker_speed")]
    pub ticker_speed: u32,
    #[serde(default)]
    pub targets: OverlayTargets,
}

fn default_ticker_speed() -> u32 {
    120
}

pub fn default_templates() -> Vec<MessageTemplate> {
    vec![
        MessageTemplate {
            id: "tpl-nursery".into(),
            name: "Nursery call".into(),
            template: "Parent of child #{code}, please come to the Nursery".into(),
            style: MessageStyle::Corner,
            position: MessagePosition::TopRight,
            severity: MessageSeverity::Notice,
            duration_secs: 45,
            ticker_passes: 0,
            ticker_speed: 120,
            targets: OverlayTargets::AudienceOnly,
        },
        MessageTemplate {
            id: "tpl-parking".into(),
            name: "Parking alert".into(),
            template: "Owner of vehicle {plate}, please move your car".into(),
            style: MessageStyle::Ticker,
            position: MessagePosition::Bottom,
            severity: MessageSeverity::Urgent,
            duration_secs: 0,
            ticker_passes: 3,
            ticker_speed: 120,
            targets: OverlayTargets::AudienceOnly,
        },
        MessageTemplate {
            id: "tpl-announcement".into(),
            name: "Scrolling notice".into(),
            template: "{message}".into(),
            style: MessageStyle::Ticker,
            position: MessagePosition::Bottom,
            severity: MessageSeverity::Normal,
            duration_secs: 0,
            ticker_passes: 2,
            ticker_speed: 110,
            targets: OverlayTargets::AudienceOnly,
        },
        MessageTemplate {
            id: "tpl-welcome".into(),
            name: "Silence phones".into(),
            template: "Welcome! Please silence mobile phones during the service.".into(),
            style: MessageStyle::Banner,
            position: MessagePosition::Bottom,
            severity: MessageSeverity::Normal,
            duration_secs: 20,
            ticker_passes: 0,
            ticker_speed: 120,
            targets: OverlayTargets::AudienceOnly,
        },
    ]
}

pub fn extract_tokens(template: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut chars = template.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if ch == '{' {
            let start = index + 1;
            let mut end = None;
            for (i, c) in chars.by_ref() {
                if c == '}' {
                    end = Some(i);
                    break;
                }
                if c == '{' {
                    break;
                }
            }
            if let Some(end) = end {
                let name = template[start..end].trim();
                if !name.is_empty() && !tokens.iter().any(|t| t == name) {
                    tokens.push(name.to_string());
                }
            }
        } else if ch == '<' && chars.peek().is_some_and(|(_, next)| *next == '>') {
            chars.next();
            if !tokens.iter().any(|t| t == "value") {
                tokens.push("value".to_string());
            }
        }
    }
    tokens
}

pub fn fill_template(template: &str, values: &HashMap<String, String>) -> String {
    let mut out = String::with_capacity(template.len());
    let mut chars = template.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if ch == '{' {
            let start = index + 1;
            let mut end = None;
            for (i, c) in chars.by_ref() {
                if c == '}' {
                    end = Some(i);
                    break;
                }
                if c == '{' {
                    out.push_str(&template[index..i]);
                    break;
                }
            }
            if let Some(end) = end {
                let name = template[start..end].trim();
                if let Some(value) = values.get(name) {
                    out.push_str(value.trim());
                } else {
                    out.push_str(&template[index..=end]);
                }
            } else if !out.ends_with(&template[index..]) {
                out.push_str(&template[index..]);
            }
        } else if ch == '<' && chars.peek().is_some_and(|(_, next)| *next == '>') {
            chars.next();
            if let Some(value) = values.get("value") {
                out.push_str(value.trim());
            }
        } else {
            out.push(ch);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn estimated_ticker_duration_ms(text: &str, passes: u32, speed: u32) -> Option<u64> {
    if passes == 0 {
        return None;
    }
    let speed = speed.clamp(40, 400) as f64;
    let text_px = (text.chars().count() as f64 * 26.0).max(200.0);
    let pass_px = 1920.0 + text_px + 120.0;
    let total_secs = (pass_px / speed) * passes as f64;
    Some((total_secs * 1000.0).ceil() as u64)
}
