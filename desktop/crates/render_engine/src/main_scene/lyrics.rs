use std::time::Instant;

use crate::scene::{millis, Fade, Transition};

use super::*;

pub(super) struct Lyric {
    pub(super) slide: SlideText,
    pub(super) opacity: Fade,
    pub(super) shown_at: Instant,
}

#[derive(Default)]
pub(super) struct Lyrics {
    pub(super) current: Option<Lyric>,
    pub(super) previous: Option<Lyric>,
    pub(super) drop_previous_at: Option<Instant>,
}

impl Lyrics {
    pub(super) fn set(&mut self, slide: &SlideText, now: Instant, fade_ms: f32, transition: Transition) {
        if self.current.as_ref().map(|c| &c.slide) == Some(slide) || (self.current.is_none() && slide.text.is_empty()) {
            return;
        }
        let duration = millis(duration(transition.kind, fade_ms));
        self.previous = self.current.take().map(|mut lyric| {
            lyric.opacity.retarget_eased(0.0, now, duration, transition.easing);
            lyric
        });
        let mut opacity = Fade::fixed(0.0, now);
        opacity.retarget_eased(1.0, now, duration, transition.easing);
        self.current = Some(Lyric { slide: slide.clone(), opacity, shown_at: now });
        self.drop_previous_at = Some(now + duration);
    }

    pub(super) fn update(&mut self, now: Instant) {
        if self.drop_previous_at.is_some_and(|at| now >= at) {
            self.previous = None;
            self.drop_previous_at = None;
        }
    }

    pub(super) fn visible(&self) -> impl Iterator<Item = (&Lyric, bool)> {
        self.previous.iter().map(|l| (l, false)).chain(self.current.iter().map(|l| (l, true))).filter(|(l, _)| !l.slide.text.is_empty())
    }

    pub(super) fn running(&self, now: Instant, reveal_ms: f32) -> bool {
        let revealing = self.current.as_ref().is_some_and(|c| now.saturating_duration_since(c.shown_at) < millis(reveal_ms));
        self.drop_previous_at.is_some() || self.current.as_ref().is_some_and(|c| c.opacity.running(now)) || revealing
    }
}
