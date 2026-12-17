use motion::{Effect, Layer, LayerKind, Prop, TextAlign, TextVertical};

use super::animate::build_motion;
use super::compile::{field_key, Frame, Timing};
use super::{Element, ElementStyle};

fn effects(style: &ElementStyle) -> Vec<Effect> {
    let mut out = Vec::new();
    if let Some(shadow) = style.shadow {
        out.push(Effect::DropShadow { offset: Prop::Static(shadow.offset), radius: Prop::Static(shadow.blur), color: Prop::Static(shadow.color), opacity: Prop::Static(shadow.opacity) });
    }
    if let Some((width, color)) = style.outline {
        out.push(Effect::Stroke { width: Prop::Static(width), color: Prop::Static(color) });
    }
    if let Some((radius, color)) = style.glow {
        out.push(Effect::Glow { radius: Prop::Static(radius), intensity: Prop::Static(1.0), color: Prop::Static(color) });
    }
    out
}

fn anchor(frame: &Frame, align: TextAlign, vertical: TextVertical) -> [f32; 2] {
    let x = match align {
        TextAlign::Left => frame.x,
        TextAlign::Center => frame.x + frame.w / 2.0,
        TextAlign::Right => frame.x + frame.w,
    };
    let y = match vertical {
        TextVertical::Top => frame.y,
        TextVertical::Middle => frame.y + frame.h / 2.0,
        TextVertical::Bottom => frame.y + frame.h,
    };
    [x, y]
}

fn inset(frame: Frame, by: f32) -> Frame {
    Frame { x: frame.x + by, y: frame.y + by * 0.5, w: (frame.w - 2.0 * by).max(1.0), h: (frame.h - by).max(1.0) }
}

pub fn text_layers(element: &Element, style: &ElementStyle, timing: &Timing) -> Vec<Layer> {
    let boxed = style.fill.is_some() || style.border.is_some();
    let frame = if boxed { inset(Frame::of(element), style.size * 0.3) } else { Frame::of(element) };
    let at = anchor(&frame, style.align, style.vertical);
    let kind = LayerKind::Text {
        field: field_key(element),
        font: style.font.clone(),
        size: style.size,
        weight: style.weight,
        italic: style.italic,
        color: Prop::Static(style.color),
        align: style.align,
        vertical: style.vertical,
        line_height: style.line_height,
        tracking: Prop::Static(style.tracking),
        box_width: Some(frame.w),
    };
    let mut layer = Layer::new(&format!("{}.text", element.id), &element.name, kind);
    let built = build_motion(element.build.as_ref(), element.opacity as f32 / 100.0, at, timing);
    layer.transform.position = built.position;
    layer.transform.opacity = built.opacity;
    layer.transform.scale = built.scale;
    layer.transform.rotation = Prop::Static(element.rotation as f32);
    layer.animators = built.animators;
    layer.effects = effects(style);
    vec![layer]
}
