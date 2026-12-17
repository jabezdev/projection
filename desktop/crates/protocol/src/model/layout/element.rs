use motion::ImageFit;
use serde::{Deserialize, Serialize};

use super::{Build, PERMILLE};
use crate::model::LookChanges;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ElementContent {
    Text {
        text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        field: Option<String>,
    },
    Image {
        path: String,
        #[serde(default)]
        fit: ImageFit,
    },
    Qr { data: String },
    Shape {
        #[serde(default)]
        radius: u32,
    },
}

fn opaque() -> u8 {
    100
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Element {
    pub id: String,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub rotation: i32,
    #[serde(default = "opaque")]
    pub opacity: u8,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub locked: bool,
    #[serde(default, skip_serializing_if = "LookChanges::is_empty")]
    pub style: LookChanges,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<Build>,
    pub content: ElementContent,
}

fn is_zero(n: &i32) -> bool {
    *n == 0
}

impl Element {
    pub fn new(id: &str, name: &str, rect: (i32, i32, i32, i32), content: ElementContent) -> Self {
        Self { id: id.into(), name: name.into(), x: rect.0, y: rect.1, w: rect.2, h: rect.3, rotation: 0, opacity: 100, hidden: false, locked: false, style: LookChanges::new(), build: None, content }
    }

    pub fn text(id: &str, name: &str, rect: (i32, i32, i32, i32), text: &str) -> Self {
        Self::new(id, name, rect, ElementContent::Text { text: text.into(), field: None })
    }

    pub fn field_box(id: &str, name: &str, rect: (i32, i32, i32, i32), key: &str, text: &str) -> Self {
        Self::new(id, name, rect, ElementContent::Text { text: text.into(), field: Some(key.into()) })
    }

    pub fn styled(mut self, pairs: &[(&str, &str)]) -> Self {
        self.style.extend(pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())));
        self
    }

    pub fn built(mut self, build: Build) -> Self {
        self.build = Some(build);
        self
    }

    pub fn field(&self) -> Option<&str> {
        match &self.content {
            ElementContent::Text { field: Some(key), .. } => Some(key),
            _ => None,
        }
    }

    pub fn set_text(&mut self, value: String) {
        if let ElementContent::Text { text, .. } = &mut self.content {
            *text = value;
        }
    }

    pub fn clamped(&self) -> (i32, i32, i32, i32) {
        let w = self.w.clamp(1, PERMILLE * 2);
        let h = self.h.clamp(1, PERMILLE * 2);
        (self.x.clamp(-PERMILLE, PERMILLE * 2), self.y.clamp(-PERMILLE, PERMILLE * 2), w, h)
    }
}
