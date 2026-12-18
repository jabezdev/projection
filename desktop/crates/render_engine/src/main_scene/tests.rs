use crate::scene::{LyricStyle, Vertical};

use super::*;

#[test]
fn geometry_matches_the_parity_reference_at_1080p() {
    let g = LyricGeometry::new(&LyricStyle::default(), (1920, 1080));
    let close = |a: f32, b: f32| (a - b).abs() < 0.01;
    assert!(close(g.area.x, 96.0) && close(g.area.y, 108.0) && close(g.area.w, 1728.0) && close(g.area.h, 864.0), "{:?}", g.area);
    assert!((g.text_style.size - 115.2).abs() < 1e-3);
    assert!((g.text_style.line_height - 138.24).abs() < 1e-3);
    let rect = g.text_box(Vertical::Bottom, 3.0 * 138.24);
    assert!((rect.y - 541.95).abs() < 0.05, "{rect:?}");
    assert!((rect.h - 430.05).abs() < 0.05, "{rect:?}");
}

#[test]
fn geometry_scales_with_width_on_other_aspects() {
    let g = LyricGeometry::new(&LyricStyle { border: 16.0, ..LyricStyle::default() }, (1440, 1080));
    let cq = 14.4;
    assert_eq!(g.area.x, 5.0 * cq);
    assert_eq!(g.area.y, 10.0 * 9.0 / 16.0 * cq);
    assert_eq!(g.border, cq);
    assert_eq!(g.text_width, 1440.0 - 10.0 * cq - 2.0 * cq - 2.0 * cq);
}

fn fonts() -> std::sync::Arc<crate::text::Fonts> {
    static FONTS: std::sync::OnceLock<std::sync::Arc<crate::text::Fonts>> = std::sync::OnceLock::new();
    FONTS.get_or_init(crate::text::Fonts::load).clone()
}

fn slide(text: &str) -> SlideText {
    SlideText { text: text.into(), ..Default::default() }
}

#[test]
fn short_slides_keep_their_size_and_long_ones_shrink_before_splitting() {
    let style = LyricStyle { font: "sans-serif".into(), ..LyricStyle::default() };
    let g = LyricGeometry::new(&style, (1920, 1080));
    let short = fit::fit(&fonts(), &g, false, &slide("Amazing grace"));
    assert!(short.fits && (short.text.lines == 1));
    let five = "one line here\ntwo line here\nthree line here\nfour line here\nfive line here\nsix line here";
    let shrunk = fit::fit(&fonts(), &g, false, &slide(five));
    assert!(shrunk.fits, "six short lines fit once shrunk: {}", shrunk.height);
    assert_eq!(split_to_fit(&fonts(), &style, (1920, 1080), &slide(five)).len(), 1);
    let long = (1..=14).map(|i| format!("line number {i}")).collect::<Vec<_>>().join("\n");
    let parts = split_to_fit(&fonts(), &style, (1920, 1080), &slide(&long));
    assert!(parts.len() >= 2, "{parts:?}");
    assert_eq!(parts.iter().map(|p| p.text.lines().count()).sum::<usize>(), 14);
    assert!(parts.iter().all(|p| fit::fit(&fonts(), &g, false, p).fits));
}

#[test]
fn a_long_verse_splits_at_a_sentence_and_keeps_its_caption() {
    let style = LyricStyle { font: "sans-serif".into(), ..LyricStyle::default() };
    let verse = "And the LORD God formed man of the dust of the ground, and breathed into his nostrils the breath of life. And man became a living soul, and the LORD God planted a garden eastward in Eden; and there he put the man whom he had formed, and out of the ground made the LORD God to grow every tree that is pleasant to the sight, and good for food.";
    let parts = split_to_fit(&fonts(), &style, (1920, 1080), &SlideText { text: verse.into(), parallel: String::new(), caption: "Genesis 2:7 (KJV)".into() });
    assert!(parts.len() >= 2, "{parts:?}");
    assert!(parts.iter().all(|p| p.caption == "Genesis 2:7 (KJV)"));
    let two = split_to_fit(&fonts(), &style, (1920, 1080), &SlideText { text: verse.into(), parallel: verse.into(), caption: String::new() });
    assert!(two.len() >= 2 && two.iter().all(|p| !p.parallel.is_empty()));
}

#[test]
fn per_output_max_lines_and_aspect_split_independently() {
    let style = LyricStyle { font: "sans-serif".into(), ..LyricStyle::default() };
    let stanza = "Line one\nLine two\nLine three\nLine four";
    let two_lines = split_to_fit_with_lines(&fonts(), &style, (1920, 1080), 2, &slide(stanza));
    assert_eq!(two_lines.len(), 2);
    assert_eq!(two_lines[0].text, "Line one\nLine two");
    assert_eq!(two_lines[1].text, "Line three\nLine four");

    let five = "One\nTwo\nThree\nFour\nFive";
    let balanced = split_to_fit_with_lines(&fonts(), &style, (1920, 1080), 3, &slide(five));
    assert_eq!(balanced.len(), 2);
    assert_eq!(balanced[0].text.lines().count(), 3);
    assert_eq!(balanced[1].text.lines().count(), 2);

    let wide = split_to_fit_with_lines(&fonts(), &style, (2560, 1080), 0, &slide("One\nTwo\nThree\nFour\nFive\nSix\nSeven\nEight"));
    let tall = split_to_fit_with_lines(&fonts(), &style, (1080, 1920), 0, &slide("One\nTwo\nThree\nFour\nFive\nSix\nSeven\nEight"));
    assert!(wide.len() > tall.len(), "wider aspect has less vertical room than portrait");
}

#[test]
fn overlay_draw_lists_and_activity_stay_idle_for_static_and_animate_for_tickers() {
    use crate::scene::{
        AnnouncementLayer, AnnouncementMode, AudienceMessageLayer, AudienceMessagePosition, AudienceMessageStyle,
        Display, LogoStyle, MainScene, OverlayAnchor, PropLayer, PropLayerKind,
    };

    let mut renderer = MainRenderer::default();
    let now = std::time::Instant::now();
    let fonts = fonts();

    let banner_scene = MainScene {
        display: Display::Live,
        audience_message: Some(AudienceMessageLayer {
            text: "Parent of #42".into(),
            style: AudienceMessageStyle::Corner,
            position: AudienceMessagePosition::TopRight,
            background: [0.08, 0.08, 0.1, 0.92],
            color: [1.0, 1.0, 1.0, 1.0],
            accent: [0.95, 0.72, 0.25, 1.0],
            started_at_ms: 0,
            ticker_speed: 120.0,
        }),
        props: vec![PropLayer {
            id: "wifi".into(),
            kind: PropLayerKind::TextBanner { text: "Guest Wi-Fi".into(), subtext: "ChurchGuest".into() },
            anchor: OverlayAnchor::BottomLeft,
            margin_x: 0.03,
            margin_y: 0.04,
            background: [0.1, 0.1, 0.12, 0.85],
            color: [1.0, 1.0, 1.0, 1.0],
            accent: [0.95, 0.72, 0.25, 1.0],
            font_size_pct: 2.5,
        }],
        announcement: Some(AnnouncementLayer {
            mode: AnnouncementMode::Fullscreen,
            title: "Welcome".into(),
            body: "Service starts soon".into(),
            image: None,
            slide_index: 0,
            slide_count: 3,
            background: [0.06, 0.08, 0.12, 1.0],
            color: [1.0, 1.0, 1.0, 1.0],
            accent: [0.95, 0.72, 0.25, 1.0],
        }),
        ..MainScene::default()
    };
    renderer.scene = banner_scene;
    let list = renderer.frame(&fonts, (1280, 720), now);
    assert!(!list.is_empty());
    assert!(!renderer.activity(now).redraw, "static overlays do not spin the GPU");

    renderer.scene.audience_message.as_mut().unwrap().style = AudienceMessageStyle::Ticker;
    assert!(renderer.activity(now).redraw, "scrolling ticker requests redraws");

    renderer.scene.display = Display::Logo;
    renderer.scene.logo_style = LogoStyle { background: [0.1, 0.15, 0.25, 1.0], standby_text: "Grace Church".into(), ..LogoStyle::default() };
    renderer.scene.audience_message = None;
    let logo_list = renderer.frame(&fonts, (1280, 720), now);
    assert!(!logo_list.is_empty());
    assert_eq!(super::overlays::format_countdown(65_000), "1:05");
    assert_eq!(super::overlays::format_countdown(-2_000), "+0:02");
}
