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

fn block(id: &str) -> Layer {
    let mut layer = text(id, "line", 84.0, 600);
    if let LayerKind::Text { box_width, .. } = &mut layer.kind {
        *box_width = Some(1100.0);
    }
    layer
}

pub fn line_stagger() -> MotionTemplate {
    let mut layer = block("text");
    let sel = selector(RangeBasis::Lines, SelectorShape::RampUp, sweep(0.9, 0.3));
    let props = AnimatorProps { opacity: Some(Prop::Static(0.0)), position: Some(Prop::Static([0.0, 50.0])), ..AnimatorProps::default() };
    layer.animators.push(animator("Line stagger", sel, props));
    lyric("preset.line-stagger", "Line stagger", 0.9, 0.3, layer)
}

pub fn current_line() -> MotionTemplate {
    let mut layer = block("text");
    let mut sel = selector(RangeBasis::Lines, SelectorShape::Square, anim(vec![(0.0, 0.0, ease_both()), (0.5, 100.0, Ease::Linear)]));
    sel.end = Prop::Static(50.0);
    let props = AnimatorProps { opacity: Some(Prop::Static(0.35)), scale: Some(Prop::Static([0.94, 0.94])), ..AnimatorProps::default() };
    layer.animators.push(animator("Dim others", sel, props));
    layer.transform.opacity = fade_in_out(0.5, 0.3);
    lyric("preset.current-line", "Current-line highlight", 0.5, 0.3, layer)
}
