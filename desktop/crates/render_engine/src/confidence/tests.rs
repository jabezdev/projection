use crate::scene::ConfidenceStyle;

use super::*;

#[test]
fn metrics_scale_with_the_screen_width() {
    let m = Metrics::new((1920, 1080), &ConfidenceStyle::default());
    assert!((m.scroll_top() - 134.4).abs() < 0.05);
    assert!((m.tape_left() - 307.2).abs() < 0.05);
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

#[test]
fn confidence_layout_places_chords_notes_and_respects_primary_only() {
    use std::sync::Mutex;
    use crate::scene::ConfidenceGroup;
    let fonts = crate::text::Fonts::load();
    let group = ConfidenceGroup {
        key: "1-0".into(),
        item: "1".into(),
        code: "V1".into(),
        title: "Grace".into(),
        color: [0.3, 0.5, 0.9, 1.0],
        lines: vec!["Amazing grace\nSublime gracia".into()],
        chords: vec![vec![(0, 0, "G".into()), (0, 8, "C".into())]],
        line_languages: vec![vec!["en".into(), "es".into()]],
        note: "Acoustic only".into(),
        slide_notes: vec!["Softly".into()],
        media: false,
    };
    let laid = layout::build_layout(&fonts, &Mutex::new(layout::TextCache::default()), std::slice::from_ref(&group), 4.0, &ConfidenceStyle::default(), (1280, 720));
    assert_eq!(laid.rows.len(), 1);
    assert!(laid.rows[0].note.is_some());
    assert_eq!(laid.rows[0].chords.len(), 2);
    assert!(laid.rows[0].chords[1].x > laid.rows[0].chords[0].x);
    assert_eq!(laid.rows[0].lines.len(), 2);

    let primary_style = ConfidenceStyle { primary_only: true, chords: false, notes: false, ..ConfidenceStyle::default() };
    let filtered = layout::build_layout(&fonts, &Mutex::new(layout::TextCache::default()), &[group], 4.0, &primary_style, (1280, 720));
    assert!(filtered.rows[0].note.is_none());
    assert!(filtered.rows[0].chords.is_empty());
    assert!(filtered.rows[0].height < laid.rows[0].height);
}
