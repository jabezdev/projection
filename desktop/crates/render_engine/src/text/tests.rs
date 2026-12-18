use std::sync::{Arc, OnceLock};

use super::*;

fn fonts() -> Arc<Fonts> {
    static FONTS: OnceLock<Arc<Fonts>> = OnceLock::new();
    FONTS.get_or_init(Fonts::load).clone()
}

#[test]
fn lines_are_css_line_boxes_and_newlines_start_paragraphs() {
    let style = TextStyle { line_height: 40.0, ..TextStyle::new("sans-serif", 32.0) };
    let laid = layout(&fonts(), "one\ntwo\n\nfour", &style, None);
    assert_eq!(laid.lines, 4);
    assert_eq!(laid.height, 160.0);
}

#[test]
fn long_text_wraps_within_the_width() {
    let style = TextStyle::new("sans-serif", 32.0);
    let text = "Amazing grace how sweet the sound that saved a wretch like me";
    let laid = layout(&fonts(), text, &style, Some(400.0));
    assert!(laid.lines > 1);
    assert!(laid.width <= 400.0 + 0.5, "{}", laid.width);
}

#[test]
fn icon_codes_become_lucide_glyphs() {
    let (expanded, icons) = expand_icons("Pray :hand-heart: at 10:30: or :nope:");
    assert_eq!(icons.len(), 1);
    assert_eq!(&expanded[icons[0].clone()], "\u{e5bd}");
    assert!(expanded.starts_with("Pray \u{e5bd} at 10:30: or :nope:"), "{expanded:?}");
    let style = TextStyle::new("sans-serif", 48.0);
    let fonts = fonts();
    let laid = layout(&fonts, ":heart:", &style, None);
    assert_eq!(laid.glyphs.len(), 1);
    let font = laid.glyphs[0].key.font_id;
    let family = fonts.with(|system| system.db().face(font).map(|f| f.families[0].0.clone()));
    assert_eq!(family.as_deref(), Some("lucide"));
    assert!(laid.width > 30.0, "an icon is about one em wide: {}", laid.width);
}

#[test]
fn letter_spacing_widens_lines() {
    let plain = TextStyle::new("sans-serif", 32.0);
    let spaced = TextStyle { letter_spacing: 10.0, ..plain.clone() };
    let a = layout(&fonts(), "spacing", &plain, None);
    let b = layout(&fonts(), "spacing", &spaced, None);
    assert!((b.width - a.width - 70.0).abs() < 1.0, "{} vs {}", a.width, b.width);
}

#[test]
fn distance_fields_measure_from_the_glyph_edge() {
    let (field, w, h) = signed_distance(&[255; 16], 4, 4, 8);
    assert_eq!((w, h), (20, 20));
    let at = |x: usize, y: usize| (field[y * 20 + x] as f32 / 255.0 - 0.5) * 16.0;
    assert!(at(10, 10) < -1.0, "inside is negative: {}", at(10, 10));
    assert!((at(14, 10) - 2.5).abs() < 0.1, "2.5 px right of the edge: {}", at(14, 10));
    assert!((at(19, 10) - 7.5).abs() < 0.1, "{}", at(19, 10));
    assert!((at(0, 0) - 8.0).abs() < 0.1, "clamped at the spread: {}", at(0, 0));
}

#[test]
fn kerning_around_spaces_is_applied_and_keeps_centering() {
    let fonts = fonts();
    let style = TextStyle { align: TextAlign::Center, ..TextStyle::new("sans-serif", 64.0) };
    let laid = layout(&fonts, "T A", &style, Some(1000.0));
    let left = laid.glyphs.first().map(|g| g.x).unwrap_or_default() as f32;
    assert!((left - (1000.0 - laid.width) / 2.0).abs() < 2.0, "centered: left {left}, width {}", laid.width);
}

#[test]
fn weights_match_like_css() {
    assert_eq!(css_weight(800, &[400, 700]), Some(700));
    assert_eq!(css_weight(300, &[400, 700]), Some(400));
    assert_eq!(css_weight(450, &[300, 400, 700]), Some(400));
    assert_eq!(css_weight(500, &[300, 700]), Some(300));
    assert_eq!(css_weight(600, &[400, 700, 900]), Some(700));
    assert_eq!(css_weight(400, &[]), None);
}

#[test]
fn missing_families_fall_back_to_installed_aliases() {
    let fonts = fonts();
    fonts.with(|system| {
        assert_eq!(fonts.resolve(system, "sans-serif"), FamilyChoice::SansSerif);
        assert_ne!(fonts.resolve(system, "Definitely Not A Font"), FamilyChoice::Named("Definitely Not A Font".into()));
    });
}

#[test]
fn geist_is_built_in_and_bold_is_wider_than_light() {
    assert!(fonts().has_family("Geist"));
    let width = |weight| layout(&fonts(), "Great is Thy faithfulness", &TextStyle { weight, ..TextStyle::new("Geist", 48.0) }, None).width;
    assert!(width(800) > width(300), "{} {}", width(800), width(300));
}

#[test]
fn sdf_gutter_reads_as_far_outside() {
    let field = [10u8, 20, 30, 40];
    let padded = with_gutter(&field, 2, 2);
    assert_eq!(padded.len(), 16);
    let inner: Vec<u8> = [5, 6, 9, 10].iter().map(|&i| padded[i]).collect();
    assert_eq!(inner, field);
    assert!([0, 1, 2, 3, 4, 7, 8, 11, 12, 13, 14, 15].iter().all(|&i| padded[i] == u8::MAX));
}

#[test]
fn right_to_left_paragraphs_start_on_the_right() {
    let fonts = fonts();
    let style = TextStyle::new("sans-serif", 48.0);
    let hebrew = layout(&fonts, "\u{5e9}\u{5dc}\u{5d5}\u{5dd} \u{5e2}\u{5d5}\u{5dc}\u{5dd}", &style, Some(1000.0));
    let left = hebrew.glyphs.iter().map(|g| g.x).min().unwrap_or_default() as f32;
    assert!(left > 1000.0 - hebrew.width - 2.0, "starts at the right edge: left {left}, width {}", hebrew.width);
    let latin = layout(&fonts, "Shalom aleichem", &style, Some(1000.0));
    assert!(latin.glyphs.iter().map(|g| g.x).min().unwrap_or(1) <= 1, "Latin text still starts at the left");
}

#[test]
fn right_to_left_words_run_right_to_left_and_keep_character_order() {
    let fonts = fonts();
    let style = TextStyle::new("sans-serif", 48.0);
    let laid = layout(&fonts, "\u{5d0}\u{5d1}\u{5d2}", &style, None);
    assert_eq!(laid.glyphs.len(), 3);
    let by_char: Vec<i32> = (0..3).map(|i| laid.glyphs.iter().find(|g| g.char_index == i).map(|g| g.x).unwrap_or_default()).collect();
    assert!(by_char[0] > by_char[1] && by_char[1] > by_char[2], "first letter sits rightmost: {by_char:?}");
}

#[test]
fn centred_and_right_aligned_text_ignore_direction() {
    let fonts = fonts();
    let hebrew = "\u{5e9}\u{5dc}\u{5d5}\u{5dd}";
    let centred = layout(&fonts, hebrew, &TextStyle { align: TextAlign::Center, ..TextStyle::new("sans-serif", 48.0) }, Some(1000.0));
    let left = centred.glyphs.iter().map(|g| g.x).min().unwrap_or_default() as f32;
    assert!((left - (1000.0 - centred.width) / 2.0).abs() < 3.0, "centred: {left} {}", centred.width);
    let right = layout(&fonts, "Amen", &TextStyle { align: TextAlign::Right, ..TextStyle::new("sans-serif", 48.0) }, Some(1000.0));
    assert!(right.glyphs.iter().map(|g| g.x).min().unwrap_or_default() as f32 > 1000.0 - right.width - 3.0);
}
