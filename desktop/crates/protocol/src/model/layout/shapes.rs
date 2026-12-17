use motion::{Color, Effect, ImageFit, Layer, LayerKind, Prop, ShapePath};

use super::animate::build_motion;
use super::compile::{Frame, Timing};
use super::{Element, ElementStyle};

fn apply(layer: &mut Layer, element: &Element, timing: &Timing, base: [f32; 2]) {
    let built = build_motion(element.build.as_ref(), element.opacity as f32 / 100.0, base, timing);
    layer.transform.position = built.position;
    layer.transform.opacity = built.opacity;
    layer.transform.scale = built.scale;
    layer.transform.rotation = Prop::Static(element.rotation as f32);
    layer.animators.extend(built.animators);
}

fn rect(frame: &Frame, radius: u32) -> ShapePath {
    let radius = (radius as f32 / 1000.0) * frame.w.min(frame.h);
    ShapePath::Rect { w: frame.w, h: frame.h, radius }
}

fn fill_layer(element: &Element, suffix: &str, frame: &Frame, radius: u32, fill: Color, border: Option<(f32, Color)>, timing: &Timing) -> Layer {
    let kind = LayerKind::Shape { path: rect(frame, radius), fill: Prop::Static(fill) };
    let mut layer = Layer::new(&format!("{}{suffix}", element.id), &element.name, kind);
    if let Some((width, color)) = border {
        layer.effects.push(Effect::Stroke { width: Prop::Static(width), color: Prop::Static(color) });
    }
    apply(&mut layer, element, timing, frame.center());
    layer
}

pub fn box_layers(element: &Element, style: &ElementStyle, timing: &Timing) -> Vec<Layer> {
    if style.fill.is_none() && style.border.is_none() {
        return Vec::new();
    }
    let frame = Frame::of(element);
    let fill = style.fill.unwrap_or([0.0; 4]);
    vec![fill_layer(element, ".box", &frame, 0, fill, style.border, timing)]
}

pub fn shape_layers(element: &Element, style: &ElementStyle, radius: u32, timing: &Timing) -> Vec<Layer> {
    let frame = Frame::of(element);
    let fill = style.fill.unwrap_or([1.0, 1.0, 1.0, 1.0]);
    vec![fill_layer(element, "", &frame, radius, fill, style.border, timing)]
}

pub fn image_layer(element: &Element, path: &str, fit: ImageFit, timing: &Timing) -> Layer {
    let frame = Frame::of(element);
    let kind = LayerKind::Image { src: path.to_string(), w: frame.w, h: frame.h, fit };
    let mut layer = Layer::new(&element.id, &element.name, kind);
    apply(&mut layer, element, timing, frame.center());
    layer
}

pub fn qr_layer(element: &Element, data: &str, timing: &Timing) -> Layer {
    let frame = Frame::of(element);
    let side = frame.w.min(frame.h);
    let kind = LayerKind::Image { src: format!("qr:{data}"), w: side, h: side, fit: ImageFit::Contain };
    let mut layer = Layer::new(&element.id, &element.name, kind);
    apply(&mut layer, element, timing, frame.center());
    layer
}
