use super::builders::*;
use crate::model::*;

fn sweep(d_in: f32, d_out: f32) -> Prop<f32> {
    anim(vec![
        (0.0, 0.0, Ease::Linear),
        (d_in, 100.0, Ease::Hold),
        (d_in, 100.0, Ease::Linear),
        (d_in + d_out, 0.0, Ease::Linear),
    ])
}

pub fn word_fade_up() -> MotionTemplate {
    let mut layer = line_layer();
    let sel = selector(RangeBasis::Words, SelectorShape::RampUp, sweep(0.8, 0.3));
    let props = AnimatorProps { opacity: Some(Prop::Static(0.0)), position: Some(Prop::Static([0.0, 40.0])), ..AnimatorProps::default() };
    layer.animators.push(animator("Word fade up", sel, props));
    lyric("preset.word-fade-up", "Per-word fade-up", 0.8, 0.3, layer)
}

pub fn word_mask_rise() -> MotionTemplate {
    let mut layer = line_layer();
    layer.masks.push(Mask {
        path: ShapePath::Rect { w: 1700.0, h: 160.0, radius: 0.0 },
        feather: Prop::Static(0.0),
        inverted: false,
        opacity: Prop::Static(1.0),
    });
    let sel = selector(RangeBasis::Words, SelectorShape::RampUp, sweep(0.8, 0.3));
    let props = AnimatorProps { position: Some(Prop::Static([0.0, 110.0])), ..AnimatorProps::default() };
    layer.animators.push(animator("Word rise", sel, props));
    lyric("preset.word-mask-rise", "Per-word mask rise", 0.8, 0.3, layer)
}

pub fn word_scale_in() -> MotionTemplate {
    let mut layer = line_layer();
    let sel = selector(RangeBasis::Words, SelectorShape::RampUp, sweep(0.8, 0.3));
    let props = AnimatorProps { opacity: Some(Prop::Static(0.0)), scale: Some(Prop::Static([0.6, 0.6])), ..AnimatorProps::default() };
    layer.animators.push(animator("Word scale in", sel, props));
    lyric("preset.word-scale-in", "Per-word scale-in", 0.8, 0.3, layer)
}
