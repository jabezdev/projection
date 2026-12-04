use super::bezier;
use crate::model::{Ease, Keyframe, Prop};

pub trait Lerp: Copy {
    fn lerp(self, other: Self, k: f32) -> Self;
}

impl Lerp for f32 {
    fn lerp(self, other: Self, k: f32) -> Self {
        self + (other - self) * k
    }
}

impl<const N: usize> Lerp for [f32; N] {
    fn lerp(self, other: Self, k: f32) -> Self {
        let mut out = self;
        for i in 0..N {
            out[i] = self[i].lerp(other[i], k);
        }
        out
    }
}

fn shape(ease: Ease, k: f32) -> f32 {
    match ease {
        Ease::Linear => k,
        Ease::Hold => 0.0,
        Ease::Bezier { out_x, out_y, in_x, in_y } => bezier::solve(out_x, out_y, in_x, in_y, k),
    }
}

fn between<T: Lerp>(a: &Keyframe<T>, b: &Keyframe<T>, t: f32) -> T {
    let span = b.t - a.t;
    if span <= 0.0 {
        return b.value;
    }
    a.value.lerp(b.value, shape(a.ease, (t - a.t) / span))
}

pub fn sample<T: Lerp + Default>(prop: &Prop<T>, t: f32) -> T {
    match prop {
        Prop::Static(v) => *v,
        Prop::Animated(keys) => {
            let (Some(first), Some(last)) = (keys.first(), keys.last()) else {
                return T::default();
            };
            if t <= first.t {
                return first.value;
            }
            if t >= last.t {
                return last.value;
            }
            let i = keys.partition_point(|k| k.t <= t);
            between(&keys[i - 1], &keys[i], t)
        }
    }
}
