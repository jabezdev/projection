use std::sync::{Arc, OnceLock};

use crate::scene::{Band, BandMode};
use crate::text::{layout, Fonts, TextAlign, TextStyle};

use super::bands::rects;

fn fonts() -> Arc<Fonts> {
    static FONTS: OnceLock<Arc<Fonts>> = OnceLock::new();
    FONTS.get_or_init(Fonts::load).clone()
}

fn band(mode: BandMode) -> Band {
    Band { mode, color: [0.0, 0.0, 0.0, 0.7], padding: 30.0 }
}

fn laid(text: &str, align: TextAlign) -> crate::text::TextLayout {
    let style = TextStyle { line_height: 40.0, align, ..TextStyle::new("sans-serif", 32.0) };
    layout(&fonts(), text, &style, Some(600.0))
}

#[test]
fn each_visible_line_has_a_box_and_blank_lines_have_none() {
    let text = laid("one\n\nthree is longer", TextAlign::Left);
    assert_eq!(text.line_boxes.len(), 2);
    assert_eq!((text.line_boxes[0].y, text.line_boxes[1].y), (0.0, 80.0));
    assert!(text.line_boxes[1].w > text.line_boxes[0].w);
}

#[test]
fn fit_each_line_hugs_every_line() {
    let text = laid("short\na much longer line", TextAlign::Center);
    let found = rects(&text, &band(BandMode::Line), 10.0, (100.0, 50.0), (0.0, 1000.0));
    assert_eq!(found.len(), 2);
    assert!(found[0].w < found[1].w);
    assert_eq!((found[0].y, found[1].y, found[0].h), (50.0, 90.0, 40.0));
    assert!(found[0].x > found[1].x, "the shorter centred line starts further in");
}

#[test]
fn the_widest_line_sets_every_band_width() {
    let text = laid("short\na much longer line", TextAlign::Center);
    let found = rects(&text, &band(BandMode::Widest), 10.0, (100.0, 50.0), (0.0, 1000.0));
    assert_eq!((found[0].x, found[0].w), (found[1].x, found[1].w));
    assert!(found[0].w >= text.width + 20.0 - 1.0);
}

#[test]
fn full_width_spans_the_given_area() {
    let text = laid("one\ntwo", TextAlign::Left);
    let found = rects(&text, &band(BandMode::Full), 10.0, (100.0, 50.0), (20.0, 900.0));
    assert!(found.iter().all(|r| r.x == 20.0 && r.w == 900.0));
}
