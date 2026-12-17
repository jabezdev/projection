use motion::{Color, TextAlign, TextVertical};

use super::{Element, Layout};
use crate::{OutputConfig, TextAlign as ConfigAlign, VerticalAlign};

pub const CQ: f32 = 19.2;
const PX: f32 = CQ / 16.0;

#[derive(Debug, Clone, PartialEq)]
pub struct ElementStyle {
    pub font: String,
    pub size: f32,
    pub weight: u16,
    pub italic: bool,
    pub color: Color,
    pub align: TextAlign,
    pub vertical: TextVertical,
    pub line_height: f32,
    pub tracking: f32,
    pub fill: Option<Color>,
    pub border: Option<(f32, Color)>,
    pub shadow: Option<ShadowStyle>,
    pub outline: Option<(f32, Color)>,
    pub glow: Option<(f32, Color)>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowStyle {
    pub offset: [f32; 2],
    pub blur: f32,
    pub color: Color,
    pub opacity: f32,
}

pub fn parse_color(value: &str, fallback: Color) -> Color {
    let hex = value.trim().trim_start_matches('#');
    let digits: Option<Vec<f32>> = match hex.len() {
        3 | 4 => hex.chars().map(|c| c.to_digit(16).map(|d| (d * 17) as f32 / 255.0)).collect(),
        6 | 8 => (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok().map(|n| n as f32 / 255.0)).collect(),
        _ => None,
    };
    match digits.as_deref() {
        Some([r, g, b]) => [*r, *g, *b, 1.0],
        Some([r, g, b, a]) => [*r, *g, *b, *a],
        _ => fallback,
    }
}

fn scaled(mut color: Color, percent: f64) -> Color {
    color[3] *= (percent as f32 / 100.0).clamp(0.0, 1.0);
    color
}

pub fn element_style(base: &OutputConfig, layout: &Layout, element: &Element) -> ElementStyle {
    let c = base.with_changes(&layout.style).with_changes(&element.style);
    let fill_color = scaled(parse_color(&c.box_color, [0.0, 0.0, 0.0, 1.0]), c.box_opacity);
    ElementStyle {
        font: c.font.clone(),
        size: c.size as f32 * CQ,
        weight: c.weight.clamp(1.0, 1000.0) as u16,
        italic: c.italic,
        color: parse_color(&c.color, [1.0; 4]),
        align: match c.align {
            ConfigAlign::Left => TextAlign::Left,
            ConfigAlign::Center => TextAlign::Center,
            ConfigAlign::Right => TextAlign::Right,
        },
        vertical: match c.vertical {
            VerticalAlign::Top => TextVertical::Top,
            VerticalAlign::Center => TextVertical::Middle,
            VerticalAlign::Bottom => TextVertical::Bottom,
        },
        line_height: c.line_height as f32,
        tracking: c.letter_spacing as f32 * PX,
        fill: (fill_color[3] > 0.0).then_some(fill_color),
        border: (c.border > 0.0).then(|| (c.border as f32 * PX, parse_color(&c.border_color, [1.0; 4]))),
        shadow: c.text_shadow.then(|| ShadowStyle {
            offset: [c.shadow_offset_x as f32 * PX, c.shadow_offset_y as f32 * PX],
            blur: c.shadow_size as f32 * PX,
            color: parse_color(&c.shadow_color, [0.0, 0.0, 0.0, 1.0]),
            opacity: (c.shadow_opacity as f32 / 100.0).clamp(0.0, 1.0),
        }),
        outline: (c.text_outline && c.outline_width > 0.0).then(|| (c.outline_width as f32 * PX, parse_color(&c.outline_color, [0.0, 0.0, 0.0, 1.0]))),
        glow: (c.text_glow && c.glow_size > 0.0).then(|| (c.glow_size as f32 * PX, scaled(parse_color(&c.glow_color, [1.0; 4]), c.glow_opacity))),
    }
}
