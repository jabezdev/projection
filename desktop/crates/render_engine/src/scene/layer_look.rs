use crate::paint::Rect;

use super::{Direction, Transition, TransitionKind};

const DRIFT: f32 = 0.06;
const ZOOM: f32 = 0.1;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayerLook {
    pub pivot: (f32, f32),
    pub offset: (f32, f32),
    pub scale: f32,
    pub opacity: f32,
    pub clip: Option<Rect>,
}

impl LayerLook {
    fn fade(opacity: f32, area: Rect) -> Self {
        Self { pivot: (area.x + area.w / 2.0, area.y + area.h / 2.0), offset: (0.0, 0.0), scale: 1.0, opacity, clip: None }
    }

    pub fn map(&self, x: f32, y: f32) -> (f32, f32) {
        (self.pivot.0 + (x - self.pivot.0) * self.scale + self.offset.0, self.pivot.1 + (y - self.pivot.1) * self.scale + self.offset.1)
    }

    pub fn map_rect(&self, rect: Rect) -> Rect {
        let (x, y) = self.map(rect.x, rect.y);
        Rect::new(x, y, rect.w * self.scale, rect.h * self.scale)
    }

    pub fn hidden(&self) -> bool {
        self.opacity <= 0.0 || self.clip.is_some_and(|c| c.w < 0.5 || c.h < 0.5)
    }
}

fn revealed(area: Rect, direction: Direction, fraction: f32) -> Rect {
    let r = fraction.clamp(0.0, 1.0);
    match direction {
        Direction::Left => Rect::new(area.right() - r * area.w, area.y, r * area.w, area.h),
        Direction::Right => Rect::new(area.x, area.y, r * area.w, area.h),
        Direction::Up => Rect::new(area.x, area.bottom() - r * area.h, area.w, r * area.h),
        Direction::Down => Rect::new(area.x, area.y, area.w, r * area.h),
    }
}

fn opposite(direction: Direction) -> Direction {
    match direction {
        Direction::Left => Direction::Right,
        Direction::Right => Direction::Left,
        Direction::Up => Direction::Down,
        Direction::Down => Direction::Up,
    }
}

impl Transition {
    pub fn look(&self, incoming: bool, progress: f32, area: Rect) -> LayerLook {
        let away = 1.0 - progress;
        let (vx, vy) = self.direction.vector();
        let sign = if incoming { -1.0 } else { 1.0 };
        match self.kind {
            TransitionKind::Cut | TransitionKind::Fade => LayerLook::fade(progress, area),
            TransitionKind::Slide => LayerLook {
                offset: (sign * vx * area.w * away, sign * vy * area.h * away),
                clip: Some(area),
                ..LayerLook::fade(1.0, area)
            },
            TransitionKind::Drift => LayerLook {
                offset: (sign * vx * area.w * DRIFT * away, sign * vy * area.h * DRIFT * away),
                ..LayerLook::fade(progress, area)
            },
            TransitionKind::Dip => LayerLook::fade((progress * 2.0 - 1.0).clamp(0.0, 1.0), area),
            TransitionKind::Zoom => LayerLook { scale: if incoming { 1.0 - ZOOM * away } else { 1.0 + ZOOM * away }, ..LayerLook::fade(progress, area) },
            TransitionKind::Wipe => {
                let clip = if incoming { revealed(area, self.direction, progress) } else { revealed(area, opposite(self.direction), progress) };
                LayerLook { clip: Some(clip), ..LayerLook::fade(1.0, area) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Rect = Rect::new(0.0, 0.0, 100.0, 50.0);

    fn transition(kind: TransitionKind, direction: Direction) -> Transition {
        Transition { kind, direction, ..Default::default() }
    }

    #[test]
    fn dip_goes_through_black_with_nothing_shown_halfway() {
        let dip = transition(TransitionKind::Dip, Direction::Left);
        assert_eq!(dip.look(false, 0.5, AREA).opacity, 0.0);
        assert_eq!(dip.look(true, 0.5, AREA).opacity, 0.0);
        assert_eq!((dip.look(true, 1.0, AREA).opacity, dip.look(false, 1.0, AREA).opacity), (1.0, 1.0));
        assert!(dip.look(true, 0.25, AREA).hidden() && dip.look(false, 0.25, AREA).hidden());
    }

    #[test]
    fn a_wipe_reveals_the_new_layer_and_keeps_the_rest_of_the_old_one() {
        let wipe = transition(TransitionKind::Wipe, Direction::Left);
        let incoming = wipe.look(true, 0.25, AREA).clip.unwrap();
        let outgoing = wipe.look(false, 0.75, AREA).clip.unwrap();
        assert_eq!((incoming.x, incoming.w), (75.0, 25.0));
        assert_eq!((outgoing.x, outgoing.w), (0.0, 75.0));
        assert!(!incoming.intersects(&outgoing));
        let down = transition(TransitionKind::Wipe, Direction::Down).look(true, 0.5, AREA).clip.unwrap();
        assert_eq!((down.y, down.h), (0.0, 25.0));
        assert!(wipe.look(true, 0.0, AREA).hidden());
    }

    #[test]
    fn zoom_grows_the_new_layer_into_place_and_the_old_one_away() {
        let zoom = transition(TransitionKind::Zoom, Direction::Left);
        assert!((zoom.look(true, 0.0, AREA).scale - 0.9).abs() < 1e-6);
        assert_eq!(zoom.look(true, 1.0, AREA).scale, 1.0);
        assert!((zoom.look(false, 0.0, AREA).scale - 1.1).abs() < 1e-6);
    }

    #[test]
    fn drift_moves_a_little_and_slide_moves_the_whole_area() {
        let drift = transition(TransitionKind::Drift, Direction::Left).look(true, 0.0, AREA);
        let slide = transition(TransitionKind::Slide, Direction::Left).look(true, 0.0, AREA);
        assert_eq!((drift.offset.0, slide.offset.0), (6.0, 100.0));
        assert_eq!((drift.opacity, slide.opacity), (0.0, 1.0));
        assert_eq!(transition(TransitionKind::Fade, Direction::Left).look(true, 0.4, AREA).offset, (0.0, 0.0));
    }
}
