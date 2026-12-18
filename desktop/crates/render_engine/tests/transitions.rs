use std::time::{Duration, Instant};

use render_engine::{Band, BandMode, Capture, Direction, LyricStyle, MainScene, OutputRole, Scene, Transition, TransitionKind};

const SIZE: (u32, u32) = (640, 360);

fn capture() -> Option<Capture> {
    match Capture::new(OutputRole::Projection) {
        Ok(capture) => Some(capture),
        Err(e) => {
            eprintln!("No GPU; skipping scene tests: {e:#}");
            None
        }
    }
}

fn pixel(frame: &[u8], x: u32, y: u32) -> [u8; 4] {
    let i = ((y * SIZE.0 + x) * 4) as usize;
    [frame[i], frame[i + 1], frame[i + 2], frame[i + 3]]
}

fn lit_columns(frame: &[u8]) -> Vec<u32> {
    (0..SIZE.0).filter(|&x| (180..SIZE.1).any(|y| pixel(frame, x, y)[0] > 128)).collect()
}

fn brightest(frame: &[u8]) -> u8 {
    (180..SIZE.1).flat_map(|y| (0..SIZE.0).map(move |x| (x, y))).map(|(x, y)| pixel(frame, x, y)[0]).max().unwrap_or(0)
}

fn scene(kind: TransitionKind, direction: Direction) -> MainScene {
    MainScene {
        text: "MMMMMM".into(),
        transition_ms: 200.0,
        transition: Transition { kind, direction, ..Default::default() },
        style: LyricStyle { size: 8.0, ..Default::default() },
        ..Default::default()
    }
}

#[test]
fn a_wipe_reveals_the_new_text_from_one_side() {
    let Some(mut capture) = capture() else { return };
    let t0 = Instant::now();
    capture.set_scene(Scene::Main(scene(TransitionKind::Wipe, Direction::Left)), t0);
    let settled = lit_columns(&capture.render(SIZE, t0 + Duration::from_millis(300)));
    let half = lit_columns(&capture.render(SIZE, t0 + Duration::from_millis(100)));
    assert!(!half.is_empty() && !settled.is_empty());
    assert!(settled[0] < SIZE.0 / 2 - 20, "the whole word spans the middle: {}", settled[0]);
    assert!(half[0] >= SIZE.0 / 2 - 1, "halfway only the right half is revealed: {}", half[0]);
}

#[test]
fn fading_through_black_shows_nothing_halfway() {
    let Some(mut capture) = capture() else { return };
    let t0 = Instant::now();
    capture.set_scene(Scene::Main(scene(TransitionKind::Dip, Direction::Left)), t0);
    assert!(brightest(&capture.render(SIZE, t0 + Duration::from_millis(80))) < 10, "still black before halfway");
    assert!(brightest(&capture.render(SIZE, t0 + Duration::from_millis(300))) >= 250, "fully in at the end");
}

#[test]
fn a_zoom_grows_the_new_text_into_place() {
    let Some(mut capture) = capture() else { return };
    let t0 = Instant::now();
    capture.set_scene(Scene::Main(scene(TransitionKind::Zoom, Direction::Left)), t0);
    let settled = lit_columns(&capture.render(SIZE, t0 + Duration::from_millis(300)));
    let early = lit_columns(&capture.render(SIZE, t0 + Duration::from_millis(150)));
    let width = |c: &[u32]| c.last().unwrap() - c.first().unwrap();
    assert!(width(&early) < width(&settled), "smaller on the way in: {} vs {}", width(&early), width(&settled));
}

#[test]
fn a_band_paints_behind_the_line() {
    let Some(mut capture) = capture() else { return };
    let band = Band { mode: BandMode::Full, color: [1.0, 0.0, 0.0, 1.0], padding: 30.0 };
    let t0 = Instant::now();
    let style = LyricStyle { size: 8.0, band: Some(band), ..Default::default() };
    capture.set_scene(Scene::Main(MainScene { style, ..scene(TransitionKind::Cut, Direction::Left) }), t0);
    let frame = capture.render(SIZE, t0);
    let red = frame.as_chunks::<4>().0.iter().filter(|p| p[0] > 200 && p[1] < 40 && p[2] < 40).count();
    assert!(red > 2000, "a full-width red band: {red} pixels");
}

#[test]
fn text_types_on_and_then_settles() {
    use render_engine::{RevealKind, TextIn};
    let Some(mut capture) = capture() else { return };
    let t0 = Instant::now();
    let style = LyricStyle { size: 8.0, text_in: Some(TextIn { kind: RevealKind::Type, ms: 400.0 }), ..Default::default() };
    capture.set_scene(Scene::Main(MainScene { style, ..scene(TransitionKind::Fade, Direction::Left) }), t0);
    let early = lit_columns(&capture.render(SIZE, t0 + Duration::from_millis(150)));
    assert!(brightest(&capture.render(SIZE, t0 + Duration::from_millis(150))) >= 250, "typed letters are fully opaque, not faded");
    assert!(capture.busy(t0 + Duration::from_millis(150)), "still animating");
    let done = lit_columns(&capture.render(SIZE, t0 + Duration::from_millis(600)));
    assert!(early.len() < done.len(), "fewer letters early: {} vs {}", early.len(), done.len());
    assert!(!capture.busy(t0 + Duration::from_millis(600)), "idle once finished");
}

#[test]
fn a_gradient_fill_shades_from_the_first_colour_to_the_second() {
    let Some(mut capture) = capture() else { return };
    let style = LyricStyle { size: 12.0, color: [1.0, 0.0, 0.0, 1.0], gradient: Some([0.0, 0.0, 1.0, 1.0]), ..Default::default() };
    let t0 = Instant::now();
    capture.set_scene(Scene::Main(MainScene { style, text: "MMM\nMMM".into(), ..scene(TransitionKind::Cut, Direction::Left) }), t0);
    let frame = capture.render(SIZE, t0);
    let lit: Vec<[u8; 4]> = (0..SIZE.1).flat_map(|y| (0..SIZE.0).map(move |x| (x, y))).map(|(x, y)| pixel(&frame, x, y)).filter(|p| p[0] as u16 + p[2] as u16 > 200).collect();
    let reddest = lit.iter().filter(|p| p[0] > 200 && p[2] < 80).count();
    let bluest = lit.iter().filter(|p| p[2] > 200 && p[0] < 80).count();
    assert!(reddest > 200 && bluest > 200, "red at the top, blue at the bottom: {reddest} red, {bluest} blue pixels");
}
