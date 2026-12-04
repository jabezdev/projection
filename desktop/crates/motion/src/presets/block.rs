use super::builders::*;
use crate::model::*;

pub fn cut() -> MotionTemplate {
    lyric("preset.cut", "Cut", 0.0, 0.0, line_layer())
}

pub fn fade() -> MotionTemplate {
    lyric("preset.fade", "Fade", 0.4, 0.3, with_opacity(line_layer(), fade_in_out(0.4, 0.3)))
}

pub fn slide_up() -> MotionTemplate {
    let mut layer = with_opacity(line_layer(), fade_in_out(0.5, 0.35));
    layer.transform.position = anim(vec![
        (0.0, [960.0, 600.0], ease_out()),
        (0.5, [960.0, 540.0], Ease::Hold),
        (0.5, [960.0, 540.0], ease_in()),
        (0.85, [960.0, 490.0], Ease::Linear),
    ]);
    lyric("preset.slide-up", "Slide up and fade", 0.5, 0.35, layer)
}

pub fn slide_side() -> MotionTemplate {
    let mut layer = with_opacity(line_layer(), fade_in_out(0.5, 0.35));
    layer.transform.position = anim(vec![
        (0.0, [860.0, 540.0], ease_out()),
        (0.5, [960.0, 540.0], Ease::Hold),
        (0.5, [960.0, 540.0], ease_in()),
        (0.85, [1060.0, 540.0], Ease::Linear),
    ]);
    lyric("preset.slide-side", "Slide side and fade", 0.5, 0.35, layer)
}

pub fn scale_pop() -> MotionTemplate {
    let mut layer = with_opacity(line_layer(), fade_in_out(0.3, 0.25));
    layer.transform.scale = anim(vec![
        (0.0, [0.7, 0.7], overshoot()),
        (0.45, [1.0, 1.0], Ease::Hold),
        (0.45, [1.0, 1.0], ease_in()),
        (0.7, [0.95, 0.95], Ease::Linear),
    ]);
    layer.transform.opacity = fade_in_out(0.3, 0.25);
    lyric("preset.scale-pop", "Scale pop", 0.45, 0.25, layer)
}

pub fn blur_in() -> MotionTemplate {
    let mut layer = with_opacity(line_layer(), fade_in_out(0.6, 0.4));
    layer.effects.push(Effect::Blur {
        radius: anim(vec![
            (0.0, 40.0, ease_out()),
            (0.6, 0.0, Ease::Hold),
            (0.6, 0.0, ease_in()),
            (1.0, 24.0, Ease::Linear),
        ]),
    });
    lyric("preset.blur-in", "Blur in", 0.6, 0.4, layer)
}
