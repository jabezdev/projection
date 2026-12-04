use crate::model::SelectorShape;

fn smooth(v: f32) -> f32 {
    v * v * (3.0 - 2.0 * v)
}

pub fn shape_value(shape: SelectorShape, u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    match shape {
        SelectorShape::Square => 1.0,
        SelectorShape::RampUp => u,
        SelectorShape::RampDown => 1.0 - u,
        SelectorShape::Triangle => 1.0 - (2.0 * u - 1.0).abs(),
        SelectorShape::Round => {
            let x = 2.0 * u - 1.0;
            (1.0 - x * x).max(0.0).sqrt()
        }
        SelectorShape::Smooth => smooth(1.0 - (2.0 * u - 1.0).abs()),
    }
}

pub fn ease(v: f32, high: f32, low: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    let (amount, target) = if v >= 0.5 { (high, v) } else { (low, v) };
    let k = (amount / 100.0).clamp(-1.0, 1.0);
    if k >= 0.0 {
        target + (smooth(target) - target) * k
    } else {
        let inv = 1.0 - smooth(1.0 - target);
        target + (inv - target) * -k
    }
}
