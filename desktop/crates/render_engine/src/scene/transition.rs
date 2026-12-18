use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TransitionKind {
    #[default]
    Fade,
    Cut,
    Slide,
    Wipe,
    Dip,
    Zoom,
    Drift,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Easing {
    #[default]
    Linear,
    Ease,
    EaseIn,
    EaseOut,
    EaseInOut,
}

impl Easing {
    pub fn apply(self, t: f32) -> f32 {
        if t <= 0.0 {
            return 0.0;
        }
        if t >= 1.0 {
            return 1.0;
        }
        match self {
            Easing::Linear => t,
            Easing::Ease => cubic_bezier(0.25, 0.1, 0.25, 1.0, t),
            Easing::EaseIn => cubic_bezier(0.42, 0.0, 1.0, 1.0, t),
            Easing::EaseOut => cubic_bezier(0.0, 0.0, 0.58, 1.0, t),
            Easing::EaseInOut => cubic_bezier(0.42, 0.0, 0.58, 1.0, t),
        }
    }
}

fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let curve = |a: f32, b: f32, t: f32| 3.0 * (1.0 - t) * (1.0 - t) * t * a + 3.0 * (1.0 - t) * t * t * b + t * t * t;
    let (mut low, mut high) = (0.0f32, 1.0f32);
    for _ in 0..24 {
        let mid = (low + high) / 2.0;
        if curve(x1, x2, mid) < x { low = mid } else { high = mid }
    }
    curve(y1, y2, (low + high) / 2.0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Direction {
    #[default]
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    pub fn vector(self) -> (f32, f32) {
        match self {
            Direction::Left => (-1.0, 0.0),
            Direction::Right => (1.0, 0.0),
            Direction::Up => (0.0, -1.0),
            Direction::Down => (0.0, 1.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Transition {
    pub kind: TransitionKind,
    pub easing: Easing,
    pub direction: Direction,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Fade {
    from: f32,
    to: f32,
    start: Instant,
    duration: Duration,
    easing: Easing,
}

impl Fade {
    pub fn fixed(value: f32, now: Instant) -> Self {
        Self { from: value, to: value, start: now, duration: Duration::ZERO, easing: Easing::Linear }
    }

    pub fn value(&self, now: Instant) -> f32 {
        let elapsed = now.saturating_duration_since(self.start);
        if elapsed >= self.duration {
            return self.to;
        }
        let t = self.easing.apply(elapsed.as_secs_f32() / self.duration.as_secs_f32());
        self.from + (self.to - self.from) * t
    }

    pub fn retarget_eased(&mut self, to: f32, now: Instant, duration: Duration, easing: Easing) {
        if to == self.to {
            return;
        }
        *self = Self { from: self.value(now), to, start: now, duration, easing };
    }

    pub fn target(&self) -> f32 {
        self.to
    }

    pub fn running(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.start) < self.duration && self.from != self.to
    }
}

pub(crate) fn millis(ms: f32) -> Duration {
    Duration::from_secs_f32(ms.max(0.0) / 1000.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retargeting_starts_from_the_current_value() {
        let t0 = Instant::now();
        let mut fade = Fade::fixed(0.0, t0);
        fade.retarget_eased(1.0, t0, Duration::from_millis(100), Easing::Linear);
        assert!((fade.value(t0 + Duration::from_millis(50)) - 0.5).abs() < 1e-3);
        fade.retarget_eased(0.0, t0 + Duration::from_millis(50), Duration::from_millis(100), Easing::Linear);
        assert!((fade.value(t0 + Duration::from_millis(100)) - 0.25).abs() < 1e-3);
        assert_eq!(fade.value(t0 + Duration::from_millis(200)), 0.0);
        assert!(!fade.running(t0 + Duration::from_millis(200)));
    }

    #[test]
    fn easings_follow_the_css_curves() {
        for easing in [Easing::Linear, Easing::Ease, Easing::EaseIn, Easing::EaseOut, Easing::EaseInOut] {
            assert_eq!(easing.apply(0.0), 0.0);
            assert!((easing.apply(1.0) - 1.0).abs() < 1e-4);
        }
        assert!(Easing::EaseIn.apply(0.25) < 0.25 && Easing::EaseOut.apply(0.25) > 0.25);
        assert!((Easing::EaseInOut.apply(0.5) - 0.5).abs() < 1e-3);
        assert!((Easing::Ease.apply(0.5) - 0.8024).abs() < 0.01, "{}", Easing::Ease.apply(0.5));
    }
}
