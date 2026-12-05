use std::time::{Duration, Instant};

use render_engine::{Capture, Display, LyricStyle, MainScene, MotionSceneInput, OutputRole, Scene};

const SIZE: (u32, u32) = (640, 360);

fn lit(frame: &[u8]) -> usize {
    frame.as_chunks::<4>().0.iter().filter(|p| p[0] > 40 || p[1] > 40 || p[2] > 40).count()
}

#[test]
fn a_preview_time_renders_a_preset_at_that_moment() {
    let Ok(mut capture) = Capture::new(OutputRole::Projection) else { return };
    let template = motion::presets::all().into_iter().next().expect("a preset");
    let fields = [("line".to_string(), "Amazing grace how sweet".to_string())].into_iter().collect();
    let scene = MainScene {
        display: Display::Live,
        motion: Some(MotionSceneInput { template, region: motion::Region::Hold, region_started_ms: 0, preview_time: Some(0.0), fields, out_at_ms: None, effects: Default::default() }),
        ..MainScene::default()
    };
    let now = Instant::now();
    capture.set_scene(Scene::Main(scene), now);
    let (frame, _) = capture.settle(SIZE, now, Duration::from_secs(2));
    assert!(lit(&frame) > 0);
}

fn preset(time: f32) -> MotionSceneInput {
    let template = motion::presets::all().into_iter().next().expect("a preset");
    let fields = [("line".to_string(), "Amazing grace how sweet".to_string())].into_iter().collect();
    MotionSceneInput { template, region: motion::Region::Hold, region_started_ms: 0, preview_time: Some(time), fields, out_at_ms: None, effects: Default::default() }
}

fn lit_in(frame: &[u8], width: u32, x0: u32, y0: u32, x1: u32, y1: u32) -> usize {
    let mut count = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            let i = ((y * width + x) * 4) as usize;
            if frame[i] > 40 || frame[i + 1] > 40 || frame[i + 2] > 40 {
                count += 1;
            }
        }
    }
    count
}

fn save(name: &str, frame: &[u8], size: (u32, u32)) {
    if let Ok(dir) = std::env::var("MOTION_PNG_DIR") {
        let _ = std::fs::create_dir_all(&dir);
        let _ = image::save_buffer(format!("{dir}/{name}.png"), frame, size.0, size.1, image::ColorType::Rgba8);
    }
}

#[test]
fn a_letterboxed_output_shows_motion_only_inside_its_area() {
    let Ok(mut capture) = Capture::new(OutputRole::Projection) else { return };
    let size = (640, 480);
    let area = [0, 60, 640, 360];
    let scene = MainScene { display: Display::Live, motion: Some(preset(1.0)), ..MainScene::default() };
    let now = Instant::now();
    capture.set_scene(Scene::Main(scene), now);
    let frame = capture.render_in(size, area, now);
    save("letterboxed", &frame, size);
    assert!(lit_in(&frame, size.0, 0, 60, 640, 420) > 0);
    assert_eq!(lit_in(&frame, size.0, 0, 0, 640, 60), 0);
    assert_eq!(lit_in(&frame, size.0, 0, 420, 640, 480), 0);
}

#[test]
fn the_lyric_box_stays_on_top_of_an_emphasis_graphic() {
    let Ok(mut capture) = Capture::new(OutputRole::Projection) else { return };
    let style = LyricStyle { size: 8.0, box_color: [1.0, 0.0, 0.0, 1.0], ..Default::default() };
    let plain = MainScene { display: Display::Live, text: "Amazing grace".into(), style, ..MainScene::default() };
    let red = |frame: &[u8]| frame.as_chunks::<4>().0.iter().filter(|p| p[0] > 200 && p[1] < 40 && p[2] < 40).count();
    let white = |frame: &[u8]| frame.as_chunks::<4>().0.iter().filter(|p| p[0] > 200 && p[1] > 200 && p[2] > 200).count();
    let now = Instant::now();
    capture.set_scene(Scene::Main(plain.clone()), now);
    let (bare, _) = capture.settle(SIZE, now, Duration::from_secs(2));
    let mut themed = Capture::new(OutputRole::Projection).expect("gpu");
    themed.set_scene(Scene::Main(MainScene { motion: Some(preset(1.0)), ..plain }), now);
    let (frame, _) = themed.settle(SIZE, now, Duration::from_secs(2));
    save("themed", &frame, SIZE);
    assert!(red(&bare) > 0);
    assert_eq!(red(&frame), red(&bare));
    assert!(white(&frame) > white(&bare));
}

#[test]
fn a_live_theme_on_a_bgra_surface_shows_lit_text() {
    let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64 - 10_000;
    for template in motion::presets::all() {
        for region in [motion::Region::In, motion::Region::Hold] {
            let Ok(mut capture) = Capture::with_format(OutputRole::Projection, wgpu::TextureFormat::Bgra8Unorm) else { return };
            let fields = [("line".to_string(), "Amazing grace how sweet".to_string())].into_iter().collect();
            let id = template.id.clone();
            let motion = MotionSceneInput { template: template.clone(), region, region_started_ms: started, preview_time: None, fields, out_at_ms: None, effects: Default::default() };
            let scene = MainScene { display: Display::Live, motion: Some(motion), ..MainScene::default() };
            let size = (640, 480);
            let area = [0, 60, 640, 360];
            let now = Instant::now();
            capture.set_scene(Scene::Main(scene), now);
            let frame = capture.render_in(size, area, now);
            save(&format!("bgra-{id}-{region:?}"), &frame, size);
            assert!(lit_in(&frame, size.0, 0, 60, 640, 420) > 0, "{id} {region:?}");
        }
    }
}
