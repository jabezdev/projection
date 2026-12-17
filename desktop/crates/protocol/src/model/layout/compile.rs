use motion::{FieldDef, Layer, MotionTemplate};

use super::shapes::{box_layers, image_layer, qr_layer, shape_layers};
use super::text::text_layers;
use super::{Element, ElementContent, Layout, CANVAS_H, CANVAS_W, PERMILLE};
use crate::OutputConfig;

pub const EXIT_MS: u32 = 300;

pub struct Frame {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Frame {
    pub fn of(element: &Element) -> Self {
        let (x, y, w, h) = element.clamped();
        let unit = |n: i32, total: f32| n as f32 * total / PERMILLE as f32;
        Frame { x: unit(x, CANVAS_W), y: unit(y, CANVAS_H), w: unit(w, CANVAS_W), h: unit(h, CANVAS_H) }
    }

    pub fn center(&self) -> [f32; 2] {
        [self.x + self.w / 2.0, self.y + self.h / 2.0]
    }
}

pub struct Timing {
    pub d_in: f32,
    pub d_out: f32,
}

pub fn field_key(element: &Element) -> String {
    element.field().map(str::to_string).unwrap_or_else(|| format!("e.{}", element.id))
}

fn timing(layout: &Layout) -> Timing {
    let d_in = layout.elements.iter().filter(|e| !e.hidden).filter_map(|e| e.build.as_ref()).map(|b| b.end_secs()).fold(0.0, f32::max);
    Timing { d_in, d_out: EXIT_MS as f32 / 1000.0 }
}

pub fn compile(base: &OutputConfig, layout: &Layout, id: &str, name: &str) -> MotionTemplate {
    let timing = timing(layout);
    let mut fields = Vec::new();
    let mut layers: Vec<Layer> = Vec::new();
    for element in layout.elements.iter().filter(|e| !e.hidden) {
        let style = super::element_style(base, layout, element);
        match &element.content {
            ElementContent::Text { text, field } => {
                fields.push(FieldDef { key: field_key(element), label: element.name.clone(), default: text.clone(), fixed: field.is_none() });
                layers.extend(box_layers(element, &style, &timing));
                layers.extend(text_layers(element, &style, &timing));
            }
            ElementContent::Shape { radius } => layers.extend(shape_layers(element, &style, *radius, &timing)),
            ElementContent::Image { path, fit } => layers.push(image_layer(element, path, *fit, &timing)),
            ElementContent::Qr { data } => layers.push(qr_layer(element, data, &timing)),
        }
    }
    MotionTemplate { id: id.into(), name: name.into(), width: CANVAS_W as u32, height: CANVAS_H as u32, fps: 60.0, duration_in: timing.d_in, duration_out: timing.d_out, duration_update: 0.0, fields, layers }
}
