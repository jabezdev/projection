use motion::{MotionTemplate, Playhead, Region};

use crate::scene::{Activity, MotionSceneInput};

const MARGIN: f32 = 0.05;

pub fn now_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as i64
}

fn local_time(input: &MotionSceneInput, now: i64) -> f32 {
    if let Some(time) = input.preview_time {
        return time.max(0.0);
    }
    (now - input.region_started_ms).max(0) as f32 / 1000.0
}

pub fn playhead(input: &MotionSceneInput, now: i64) -> Playhead {
    match input.region {
        Region::Hold => Playhead::new(Region::Hold, 0.0),
        region => Playhead::new(region, local_time(input, now)),
    }
}

fn region_duration(template: &MotionTemplate, region: Region) -> f32 {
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
    input.region != Region::Hold && local_time(input, now) < region_duration(&input.template, input.region) + MARGIN
}

pub fn activity(input: Option<&MotionSceneInput>, now: i64) -> Activity {
    let running = input.is_some_and(|i| animating(i, now));
    Activity { redraw: running, settled: !running, generation: 0, loading: false }
}
