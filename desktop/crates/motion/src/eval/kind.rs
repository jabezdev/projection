use std::collections::HashMap;

use super::animators::glyph_states;
use super::sample::sample;
use crate::frame::{GlyphUnits, LayerFrameKind, TextStyle};
use crate::model::{Layer, LayerKind, MotionTemplate};

fn field_text(template: &MotionTemplate, fields: &HashMap<String, String>, key: &str) -> String {
    if let Some(v) = fields.get(key) {
        return v.clone();
    }
    template.fields.iter().find(|f| f.key == key).map(|f| f.default.clone()).unwrap_or_default()
}

pub fn frame_kind(
    template: &MotionTemplate,
    layer: &Layer,
    t: f32,
    fields: &HashMap<String, String>,
    units: &dyn Fn(&str) -> Option<GlyphUnits>,
) -> LayerFrameKind {
    match &layer.kind {
        LayerKind::Text { field, font, size, weight, italic, color, align, vertical, line_height, tracking, box_width } => {
            let style = TextStyle {
                font: font.clone(),
                size: *size,
                weight: *weight,
                italic: *italic,
                color: sample(color, t),
                align: *align,
                vertical: *vertical,
                line_height: *line_height,
                tracking: sample(tracking, t),
                box_width: *box_width,
            };
            let units = units(&layer.id).unwrap_or_default();
            let glyphs = glyph_states(&layer.animators, t, &units);
            LayerFrameKind::Text { text: field_text(template, fields, field), style, glyphs }
        }
        LayerKind::Shape { path, fill } => LayerFrameKind::Shape { path: path.clone(), fill: sample(fill, t) },
        LayerKind::Solid { color, w, h } => LayerFrameKind::Solid { color: sample(color, t), w: *w, h: *h },
        LayerKind::Image { src, w, h, fit } => LayerFrameKind::Image { src: src.clone(), w: *w, h: *h, fit: *fit },
    }
}
