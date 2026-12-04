use std::time::{Duration, Instant};

use render_engine::{Capture, Display, MainScene, MotionSceneInput, OutputRole, Scene};

const SIZE: (u32, u32) = (640, 360);

fn lit(frame: &[u8]) -> usize {
    frame.chunks_exact(4).filter(|p| p[0] > 40 || p[1] > 40 || p[2] > 40).count()
}

#[test]
fn a_preview_time_renders_a_preset_at_that_moment() {
    let Ok(mut capture) = Capture::new(OutputRole::Projection) else { return };
    let template = motion::presets::all().into_iter().next().expect("a preset");
    let fields = [("line".to_string(), "Amazing grace how sweet".to_string())].into_iter().collect();
    let scene = MainScene {
        display: Display::Live,
        motion: Some(MotionSceneInput { template, region: motion::Region::Hold, region_started_ms: 0, preview_time: Some(0.0), fields }),
        ..MainScene::default()
    };
    let now = Instant::now();
    capture.set_scene(Scene::Main(scene), now);
    let (frame, _) = capture.settle(SIZE, now, Duration::from_secs(2));
    assert!(lit(&frame) > 0);
}
