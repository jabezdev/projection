use motion::{AnimatorProps, Ease, Keyframe, Prop, RangeBasis, RangeSelector, SelectorShape, TextAnimator, Vec2};

use super::compile::Timing;
use super::{Build, BuildKind};

const TRAVEL: f32 = 60.0;
const ZOOM_FROM: f32 = 0.8;

pub struct Built {
    pub opacity: Prop<f32>,
    pub position: Prop<Vec2>,
    pub scale: Prop<Vec2>,
    pub animators: Vec<TextAnimator>,
}

fn ease_out() -> Ease {
    Ease::Bezier { out_x: 0.16, out_y: 1.0, in_x: 0.3, in_y: 1.0 }
}

fn ease_in() -> Ease {
    Ease::Bezier { out_x: 0.7, out_y: 0.0, in_x: 0.84, in_y: 0.0 }
}

fn keys<T>(frames: Vec<(f32, T, Ease)>) -> Prop<T> {
    let mut out: Vec<Keyframe<T>> = Vec::new();
    for (t, value, ease) in frames {
        out.push(Keyframe { t, value, ease });
    }
    Prop::Animated(out)
}

fn opacity(level: f32, build: Option<&Build>, timing: &Timing) -> Prop<f32> {
    let Timing { d_in, d_out } = *timing;
    if d_in <= 0.0 && d_out <= 0.0 {
        return Prop::Static(level);
    }
    let mut frames = Vec::new();
    match build.filter(|b| b.kind != BuildKind::Lines) {
        Some(b) => {
            let start = b.delay_ms as f32 / 1000.0;
            if start > 0.0 {
                frames.push((0.0, 0.0, Ease::Hold));
            }
            frames.push((start, 0.0, ease_out()));
            frames.push((b.end_secs(), level, Ease::Hold));
        }
        None => frames.push((0.0, level, Ease::Hold)),
    }
    frames.push((d_in.max(frames.last().map_or(0.0, |f| f.0)), level, ease_in()));
    frames.push((d_in + d_out, 0.0, Ease::Linear));
    keys(frames)
}

fn moved(build: Option<&Build>, base: Vec2) -> Option<(Vec2, &Build)> {
    let build = build?;
    let from = match build.kind {
        BuildKind::SlideUp => [base[0], base[1] + TRAVEL],
        BuildKind::SlideDown => [base[0], base[1] - TRAVEL],
        BuildKind::SlideLeft => [base[0] + TRAVEL, base[1]],
        BuildKind::SlideRight => [base[0] - TRAVEL, base[1]],
        _ => return None,
    };
    Some((from, build))
}

fn position(build: Option<&Build>, base: Vec2) -> Prop<Vec2> {
    match moved(build, base) {
        Some((from, b)) => keys(vec![(b.delay_ms as f32 / 1000.0, from, ease_out()), (b.end_secs(), base, Ease::Linear)]),
        None => Prop::Static(base),
    }
}

fn scale(build: Option<&Build>) -> Prop<Vec2> {
    match build.filter(|b| b.kind == BuildKind::Zoom) {
        Some(b) => keys(vec![(b.delay_ms as f32 / 1000.0, [ZOOM_FROM, ZOOM_FROM], ease_out()), (b.end_secs(), [1.0, 1.0], Ease::Linear)]),
        None => Prop::Static([1.0, 1.0]),
    }
}

fn lines(build: Option<&Build>) -> Vec<TextAnimator> {
    let Some(b) = build.filter(|b| b.kind == BuildKind::Lines) else { return Vec::new() };
    let start = b.delay_ms as f32 / 1000.0;
    let sweep = keys(vec![(start, 0.0, Ease::Linear), (b.end_secs(), 100.0, Ease::Linear)]);
    let selector = RangeSelector { basis: RangeBasis::Lines, shape: SelectorShape::RampUp, offset: sweep, ..RangeSelector::default() };
    let props = AnimatorProps { opacity: Some(Prop::Static(0.0)), position: Some(Prop::Static([0.0, TRAVEL * 0.8])), ..AnimatorProps::default() };
    vec![TextAnimator { name: "Line by line".into(), selector, props }]
}

pub fn build_motion(build: Option<&Build>, level: f32, base: Vec2, timing: &Timing) -> Built {
    Built { opacity: opacity(level, build, timing), position: position(build, base), scale: scale(build), animators: lines(build) }
}
