use motion::{MotionTemplate, Playhead, Region};

use crate::scene::{Activity, MotionSceneInput};

use super::envelope;

const MARGIN: f32 = 0.05;

pub fn now_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64
}

pub fn current(input: &MotionSceneInput, now: i64) -> (Region, f32) {
    if let Some(time) = input.preview_time {
        return (input.region, time.max(0.0));
    }
    let (region, started) = match input.out_at_ms {
        Some(at) if input.region != Region::Out && now >= at => (Region::Out, at),
        _ => (input.region, input.region_started_ms),
    };
    (region, (now - started).max(0) as f32 / 1000.0)
}

pub fn playhead(input: &MotionSceneInput, now: i64) -> Playhead {
    let (region, _) = current(input, now);
    if envelope::chosen(&input.effects, region).is_some() {
        return Playhead::new(Region::Hold, 0.0);
    }
    match current(input, now) {
        (Region::Hold, _) => Playhead::new(Region::Hold, 0.0),
        (region, local) => Playhead::new(region, local),
    }
}

fn region_duration(input: &MotionSceneInput, region: Region) -> f32 {
    if let Some(effect) = envelope::chosen(&input.effects, region) {
        return effect.secs;
    }
    let template: &MotionTemplate = &input.template;
    match region {
        Region::In => template.duration_in,
        Region::Out => template.duration_out,
        Region::Update => template.duration_update,
        Region::Hold => 0.0,
    }
}

pub fn animating(input: &MotionSceneInput, now: i64) -> bool {
    if input.preview_time.is_some() {
        return false;
    }
    let (region, local) = current(input, now);
    if region == Region::Hold {
        return envelope::chosen(&input.effects, region).is_some_and(|e| envelope::moves(e, region));
    }
    local < region_duration(input, region) + MARGIN
}

pub fn activity(inputs: &[MotionSceneInput], now: i64) -> Activity {
    let running = inputs.iter().any(|i| animating(i, now));
    Activity { redraw: running, settled: !running, generation: 0, loading: false }
}
