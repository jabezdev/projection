use super::builders::*;
use crate::model::*;

fn opacity_only(v: f32) -> AnimatorProps {
    AnimatorProps { opacity: Some(Prop::Static(v)), ..AnimatorProps::default() }
}

fn reveal_offset(d_in: f32, d_out: f32) -> Prop<f32> {
    anim(vec![
        (0.0, 0.0, Ease::Linear),
        (d_in, 100.0, Ease::Hold),
        (d_in, 100.0, Ease::Linear),
        (d_in + d_out, 0.0, Ease::Linear),
    ])
}

pub fn typewriter() -> MotionTemplate {
    let mut layer = line_layer();
    let sel = selector(RangeBasis::CharsNoSpaces, SelectorShape::Square, reveal_offset(1.2, 0.3));
    layer.animators.push(animator("Typewriter", sel, opacity_only(0.0)));
    lyric("preset.typewriter", "Typewriter", 1.2, 0.3, layer)
}

pub fn char_fade_up() -> MotionTemplate {
    let mut layer = line_layer();
    let sel = selector(RangeBasis::Chars, SelectorShape::RampUp, reveal_offset(0.9, 0.3));
    let props = AnimatorProps { opacity: Some(Prop::Static(0.0)), position: Some(Prop::Static([0.0, 30.0])), ..AnimatorProps::default() };
    layer.animators.push(animator("Char fade up", sel, props));
    lyric("preset.char-fade-up", "Per-character fade-up", 0.9, 0.3, layer)
}

pub fn char_random() -> MotionTemplate {
    let mut layer = line_layer();
    let mut sel = selector(RangeBasis::Chars, SelectorShape::Smooth, reveal_offset(0.8, 0.3));
    sel.randomize = true;
    sel.seed = 7;
    layer.animators.push(animator("Random fade", sel, opacity_only(0.0)));
    lyric("preset.char-random", "Random character fade", 0.8, 0.3, layer)
}

pub fn tracking_in() -> MotionTemplate {
    let mut layer = with_opacity(line_layer(), fade_in_out(0.7, 0.3));
    if let LayerKind::Text { tracking, .. } = &mut layer.kind {
        *tracking = anim(vec![
            (0.0, 40.0, ease_out()),
            (0.7, 0.0, Ease::Hold),
            (0.7, 0.0, ease_in()),
            (1.0, 10.0, Ease::Linear),
        ]);
    }
    lyric("preset.tracking-in", "Tracking in", 0.7, 0.3, layer)
}
