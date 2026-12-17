mod animate;
mod build;
mod compile;
mod element;
mod shapes;
mod stage_starters;
mod starters;
mod style;
mod text;
mod timer;
mod tokens;
mod vars;

pub use build::{Build, BuildKind};
pub use compile::{compile, EXIT_MS};
pub use element::{Element, ElementContent};
pub use motion::ImageFit;
pub use starters::{starter_layouts, StarterLayout};
pub use style::{element_style, ElementStyle};
pub use timer::{format_clock, timer_view, timer_vars, TimerTone, TimerView};
pub use tokens::{expand, tokens_in, TOKEN_NAMES};
pub use vars::{program_vars, vars_put, Vars};

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::LookChanges;

pub const CANVAS_W: f32 = 1920.0;
pub const CANVAS_H: f32 = 1080.0;
pub const PERMILLE: i32 = 1000;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum LayoutKind {
    #[default]
    Slide,
    LowerThird,
    Stage,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Layout {
    #[serde(default)]
    pub kind: LayoutKind,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub style: LookChanges,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub variables: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub slide_styles: BTreeMap<String, LookChanges>,
    #[serde(default)]
    pub elements: Vec<Element>,
}

impl Layout {
    pub fn element(&self, id: &str) -> Option<&Element> {
        self.elements.iter().find(|e| e.id == id)
    }

    pub fn fields(&self) -> impl Iterator<Item = (&str, &Element)> {
        self.elements.iter().filter_map(|e| e.field().map(|key| (key, e)))
    }

    pub fn with_values(&self, values: &BTreeMap<String, String>) -> Layout {
        let mut layout = self.clone();
        for element in &mut layout.elements {
            let Some(value) = element.field().and_then(|key| values.get(key)).cloned() else { continue };
            element.set_text(value);
        }
        layout
    }

    pub fn for_step(&self, step: Option<u32>) -> Layout {
        let mut layout = self.clone();
        if let Some(changes) = step.and_then(|s| self.slide_styles.get(&s.to_string())) {
            layout.style.extend(changes.iter().map(|(k, v)| (k.clone(), v.clone())));
        }
        layout
    }

    pub fn primary_field(&self) -> Option<&str> {
        self.fields().map(|(key, _)| key).find(|key| *key == "text").or_else(|| self.fields().next().map(|(key, _)| key))
    }

    pub fn with_overrides(&self, overrides: &BTreeMap<String, LookChanges>) -> Layout {
        let mut layout = self.clone();
        for element in &mut layout.elements {
            if let Some(changes) = overrides.get(&element.id) {
                element.style.extend(changes.iter().map(|(k, v)| (k.clone(), v.clone())));
            }
        }
        layout
    }
}

#[cfg(test)]
mod tests;
