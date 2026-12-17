use std::collections::HashMap;
use std::sync::Arc;

use motion::{GlyphUnits, LayerKind, MotionTemplate, TextAlign as MotionAlign, TextStyle as MotionStyle};

use crate::text::{glyph_units, layout, Fonts, TextAlign, TextLayout, TextStyle};

const LIMIT: usize = 128;

#[derive(Clone, PartialEq, Eq, Hash)]
struct Key {
    text: String,
    font: String,
    size: u32,
    weight: u16,
    italic: bool,
    line_height: u32,
    tracking: u32,
    box_width: Option<u32>,
    align: u8,
}

#[derive(Clone)]
pub struct Laid {
    pub layout: Arc<TextLayout>,
    pub units: GlyphUnits,
}

#[derive(Default)]
pub struct TextCache {
    entries: HashMap<Key, Laid>,
}

fn align(a: MotionAlign) -> TextAlign {
    match a {
        MotionAlign::Left => TextAlign::Left,
        MotionAlign::Center => TextAlign::Center,
        MotionAlign::Right => TextAlign::Right,
    }
}

impl TextCache {
    pub fn get(&mut self, fonts: &Fonts, text: &str, style: &MotionStyle) -> Laid {
        let key = Key {
            text: text.to_string(),
            font: style.font.clone(),
            size: style.size.to_bits(),
            weight: style.weight,
            italic: style.italic,
            line_height: style.line_height.to_bits(),
            tracking: style.tracking.to_bits(),
            box_width: style.box_width.map(f32::to_bits),
            align: style.align as u8,
        };
        if let Some(found) = self.entries.get(&key) {
            return found.clone();
        }
        if self.entries.len() >= LIMIT {
            self.entries.clear();
        }
        let text_style = TextStyle {
            family: style.font.clone(),
            size: style.size,
            weight: style.weight,
            italic: style.italic,
            line_height: style.size * style.line_height,
            letter_spacing: style.tracking,
            align: align(style.align),
        };
        let laid = layout(fonts, text, &text_style, style.box_width);
        let units = glyph_units(&laid, text);
        let entry = Laid { layout: Arc::new(laid), units };
        self.entries.insert(key, entry.clone());
        entry
    }

    pub fn units_for(&mut self, fonts: &Fonts, template: &MotionTemplate, fields: &HashMap<String, String>, id: &str) -> Option<GlyphUnits> {
        let layer = template.layers.iter().find(|l| l.id == id)?;
        let LayerKind::Text { field, font, size, weight, italic, align, vertical, line_height, box_width, .. } = &layer.kind else { return None };
        let text = fields.get(field).cloned().or_else(|| template.fields.iter().find(|f| &f.key == field).map(|f| f.default.clone())).unwrap_or_default();
        let style = MotionStyle {
            font: font.clone(),
            size: *size,
            weight: *weight,
            italic: *italic,
            color: [1.0; 4],
            align: *align,
            vertical: *vertical,
            line_height: *line_height,
            tracking: 0.0,
            box_width: *box_width,
        };
        Some(self.get(fonts, &text, &style).units)
    }
}
