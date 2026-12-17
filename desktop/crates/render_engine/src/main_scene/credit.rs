use std::sync::Arc;

use crate::paint::{with_alpha, DrawList, Rect, TextEffects};
use crate::scene::LyricStyle;
use crate::text::{TextLayout, TextStyle};

#[derive(Debug, Clone, PartialEq)]
pub struct CreditGeometry {
    pub style: TextStyle,
    pub width: f32,
    pub x: f32,
    pub inset: f32,
    pub screen_height: f32,
    pub top: bool,
    pub opacity: f32,
    pub color: [f32; 4],
    pub effects: TextEffects,
}

impl CreditGeometry {
    pub fn new(style: &LyricStyle, text_style: &TextStyle, area: Rect, size: (u32, u32)) -> Self {
        let cq = size.0 as f32 / 100.0;
        let font_size = style.credit_size * cq;
        let own = TextStyle { size: font_size, line_height: font_size * 1.3, weight: 500, italic: false, letter_spacing: 0.0, ..text_style.clone() };
        Self {
            style: own,
            width: area.w.max(1.0),
            x: area.x,
            inset: 0.9 * cq,
            screen_height: size.1 as f32,
            top: style.credit_top,
            opacity: style.credit_opacity,
            color: style.color,
            effects: TextEffects { shadow: Some(([0.0, 0.0, 0.0, 0.75], 0.0, 0.12 * cq, 0.35 * cq)), glow: None, outline: None },
        }
    }

    pub fn draw(&self, list: &mut DrawList, laid: Option<&Arc<TextLayout>>, progress: f32) {
        let Some(laid) = laid else { return };
        let y = if self.top { self.inset } else { self.screen_height - self.inset - laid.height };
        let alpha = progress * self.opacity;
        list.text_with_effects(laid, self.x, y, with_alpha(self.color, alpha), self.effects.with_alpha(alpha));
    }
}
