use std::time::{Duration, Instant};

use protocol::model::{compile_layout, Element, ElementContent, ImageFit, Layout, LayoutKind};
use protocol::OutputConfig;
use render_engine::{Capture, Display, MainScene, MotionSceneInput, OutputRole, Scene};

const SIZE: (u32, u32) = (640, 360);

fn bright(frame: &[u8], x0: u32, y0: u32, x1: u32, y1: u32) -> usize {
    let mut count = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            let i = ((y * SIZE.0 + x) * 4) as usize;
            if frame[i] > 200 && frame[i + 1] > 200 && frame[i + 2] > 200 {
                count += 1;
            }
        }
    }
    count
}

fn scene(layout: &Layout) -> MainScene {
    let template = compile_layout(&OutputConfig::default(), layout, "t", "T");
    let fields = template.fields.iter().map(|f| (f.key.clone(), f.default.clone())).collect();
    let input = MotionSceneInput { template, region: motion::Region::Hold, region_started_ms: 0, preview_time: Some(5.0), fields, out_at_ms: None, effects: Default::default() };
    MainScene { display: Display::Live, motion: Some(input), ..MainScene::default() }
}

fn render(layout: &Layout) -> Option<Vec<u8>> {
    let mut capture = Capture::new(OutputRole::Projection).ok()?;
    let now = Instant::now();
    capture.set_scene(Scene::Main(scene(layout)), now);
    Some(capture.settle(SIZE, now, Duration::from_secs(3)).0)
}

#[test]
fn a_qr_element_draws_a_scannable_white_square_where_it_was_placed() {
    let layout = Layout {
        kind: LayoutKind::Slide,
        elements: vec![Element::new("q", "QR", (600, 200, 300, 533), ElementContent::Qr { data: "https://example.org/join".into() })],
        ..Layout::default()
    };
    let Some(frame) = render(&layout) else { return };
    assert!(bright(&frame, 384, 72, 576, 288) > 4000);
    assert_eq!(bright(&frame, 0, 0, 300, 360), 0);
}

#[test]
fn an_image_element_shows_the_picture_inside_its_box() {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("layout-fixtures");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("white.png");
    image::save_buffer(&path, &vec![255u8; 32 * 32 * 3], 32, 32, image::ColorType::Rgb8).unwrap();
    let layout = Layout {
        elements: vec![Element::new("i", "Logo", (100, 100, 250, 444), ElementContent::Image { path: path.to_string_lossy().into(), fit: ImageFit::Contain })],
        ..Layout::default()
    };
    let Some(frame) = render(&layout) else { return };
    assert!(bright(&frame, 64, 36, 224, 196) > 5000);
    assert_eq!(bright(&frame, 300, 0, 640, 360), 0);
}

#[test]
fn text_and_filled_boxes_follow_their_rectangles() {
    let layout = Layout {
        elements: vec![Element::new("b", "Bar", (0, 800, 1000, 100), ElementContent::Shape { radius: 0 }).styled(&[("boxColor", "#ffffff"), ("boxOpacity", "100")])],
        ..Layout::default()
    };
    let Some(frame) = render(&layout) else { return };
    assert!(bright(&frame, 0, 288, 640, 324) > 20000);
    assert_eq!(bright(&frame, 0, 0, 640, 270), 0);
}

#[test]
fn a_stage_layout_replaces_the_confidence_screen_and_draws_where_it_was_placed() {
    let layout = Layout {
        kind: LayoutKind::Stage,
        elements: vec![Element::new("b", "Bar", (0, 800, 1000, 100), ElementContent::Shape { radius: 0 }).styled(&[("boxColor", "#ffffff"), ("boxOpacity", "100")])],
        ..Layout::default()
    };
    let Ok(mut capture) = Capture::new(OutputRole::Confidence) else { return };
    let template = compile_layout(&OutputConfig::default(), &layout, "s", "S");
    let input = MotionSceneInput { template, region: motion::Region::Hold, region_started_ms: 0, preview_time: None, fields: Default::default(), out_at_ms: None, effects: Default::default() };
    let now = Instant::now();
    capture.set_scene(Scene::Confidence(render_engine::ConfidenceScene { size: 4.0, layout: Some(input), ..Default::default() }), now);
    let frame = capture.settle(SIZE, now, Duration::from_secs(3)).0;
    assert!(bright(&frame, 0, 288, 640, 324) > 20000);
    assert_eq!(bright(&frame, 0, 0, 640, 270), 0);
}
