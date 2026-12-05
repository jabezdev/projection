use crate::scene::ConfidenceStyle;

use super::*;

#[test]
fn metrics_scale_with_the_screen_width() {
    let m = Metrics::new((1920, 1080), &ConfidenceStyle::default());
    assert!((m.scroll_top() - 134.4).abs() < 0.05);
    assert!((m.tape_left() - 288.0).abs() < 0.05);
    assert!((m.text_x() - 192.0).abs() < 0.1);
    assert!((m.text_width() - 1670.4).abs() < 0.1);
    let bare = Metrics::new((1920, 1080), &ConfidenceStyle { clock: false, tape: false, ..ConfidenceStyle::default() });
    assert_eq!(bare.scroll_top(), 0.0);
    assert_eq!(bare.with_stage(true).scroll_height(), 1080.0 - 201.6);
}

#[test]
fn saturate_and_mix_follow_css() {
    let gray = saturate([1.0, 0.0, 0.0, 1.0], 0.0);
    assert!((gray[0] - 0.213).abs() < 1e-6 && (gray[1] - 0.213).abs() < 1e-6);
    assert_eq!(mix([1.0, 1.0, 1.0, 1.0], 0.25, [0.0, 0.0, 0.0, 1.0])[0], 0.25);
}
