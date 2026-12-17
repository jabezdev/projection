use crate::model::*;

pub const WHITE: Color = [1.0, 1.0, 1.0, 1.0];
pub const YELLOW: Color = [1.0, 0.85, 0.2, 1.0];
pub const DIM: Color = [1.0, 1.0, 1.0, 0.35];
pub const BAR: Color = [0.95, 0.75, 0.1, 1.0];

pub fn ease_out() -> Ease {
    Ease::Bezier { out_x: 0.16, out_y: 1.0, in_x: 0.3, in_y: 1.0 }
}

pub fn ease_in() -> Ease {
    Ease::Bezier { out_x: 0.7, out_y: 0.0, in_x: 0.84, in_y: 0.0 }
}

pub fn ease_both() -> Ease {
    Ease::Bezier { out_x: 0.65, out_y: 0.0, in_x: 0.35, in_y: 1.0 }
}

pub fn overshoot() -> Ease {
    Ease::Bezier { out_x: 0.34, out_y: 1.56, in_x: 0.64, in_y: 1.0 }
}

pub fn kf<T>(t: f32, value: T, ease: Ease) -> Keyframe<T> {
    Keyframe { t, value, ease }
}

pub fn anim<T>(frames: Vec<(f32, T, Ease)>) -> Prop<T> {
    Prop::Animated(frames.into_iter().map(|(t, v, e)| kf(t, v, e)).collect())
}


pub fn fade_in_out(d_in: f32, d_out: f32) -> Prop<f32> {
    anim(vec![
        (0.0, 0.0, ease_out()),
        (d_in, 1.0, Ease::Hold),
        (d_in, 1.0, ease_in()),
        (d_in + d_out, 0.0, Ease::Linear),
    ])
}

pub fn text(id: &str, field: &str, size: f32, weight: u16) -> Layer {
    let kind = LayerKind::Text {
        field: field.into(),
        font: "Geist".into(),
        size,
        weight,
        italic: false,
        color: Prop::Static(WHITE),
        align: TextAlign::Center,
        vertical: TextVertical::Middle,
        line_height: 1.2,
        tracking: Prop::Static(0.0),
        box_width: Some(1600.0),
    };
    let mut layer = Layer::new(id, field, kind);
    layer.transform.position = Prop::Static([960.0, 540.0]);
    layer
}

pub fn line_layer() -> Layer {
    text("text", "line", 84.0, 600)
}

pub fn shape(id: &str, w: f32, h: f32, color: Color) -> Layer {
    Layer::new(id, id, LayerKind::Shape { path: ShapePath::Rect { w, h, radius: 0.0 }, fill: Prop::Static(color) })
}

pub fn field(key: &str, label: &str, default: &str) -> FieldDef {
    FieldDef { key: key.into(), label: label.into(), default: default.into(), fixed: false }
}

pub fn selector(basis: RangeBasis, shape: SelectorShape, offset: Prop<f32>) -> RangeSelector {
    RangeSelector { basis, shape, offset, ..RangeSelector::default() }
}

pub fn animator(name: &str, selector: RangeSelector, props: AnimatorProps) -> TextAnimator {
    TextAnimator { name: name.into(), selector, props }
}

pub fn template(id: &str, name: &str, d_in: f32, d_out: f32, fields: Vec<FieldDef>, layers: Vec<Layer>) -> MotionTemplate {
    MotionTemplate { id: id.into(), name: name.into(), duration_in: d_in, duration_out: d_out, fields, layers, ..MotionTemplate::default() }
}

pub fn lyric(id: &str, name: &str, d_in: f32, d_out: f32, layer: Layer) -> MotionTemplate {
    template(id, name, d_in, d_out, vec![field("line", "Line", "Amazing grace, how sweet the sound")], vec![layer])
}


pub fn with_opacity(mut layer: Layer, opacity: Prop<f32>) -> Layer {
    layer.transform.opacity = opacity;
    layer
}


