use super::*;

#[test]
fn default_outputs_have_projection_and_confidence() {
    let config = OutputsConfig::default();
    config.validate().unwrap();
    assert_eq!(config.outputs.len(), 2);
    assert_eq!(config.outputs[0].id, MAIN_AUDIENCE);
    assert_eq!(config.outputs[0].kind, OutputKind::Audience);
    assert!(config.outputs[0].is_permanent());
    assert!(config.outputs[0].hide_cursor);
    assert_eq!(config.outputs[1].id, MAIN_STAGE);
    assert_eq!(config.outputs[1].kind, OutputKind::Stage);
    assert!(config.outputs[1].is_permanent());
}

#[test]
fn adding_and_removing_outputs_enforces_limits_and_permanence() {
    let mut config = OutputsConfig::default();
    let lt = config.add(OutputKind::LowerThird).unwrap().clone();
    assert_eq!(lt.id, "output-3");
    assert_eq!(lt.name, "Lower third");
    assert_eq!(lt.look.as_deref(), Some("lower-third"));
    assert_eq!(lt.max_lines, 2);
    assert!(!lt.layers.background);
    assert!(lt.layers.lower_third);

    let screen = config.add(OutputKind::Audience).unwrap().clone();
    assert_eq!(screen.id, "output-4");
    assert_eq!(screen.name, "Screen 2");

    while config.outputs.len() < MAX_OUTPUTS {
        config.add(OutputKind::Stage).unwrap();
    }
    assert!(config.add(OutputKind::Audience).is_err());
    assert!(config.remove(MAIN_AUDIENCE).is_err());
    assert!(config.remove(MAIN_STAGE).is_err());
    config.remove(&lt.id).unwrap();
    assert!(config.get(&lt.id).is_none());
    config.validate().unwrap();
}

#[test]
fn repaired_restores_permanent_outputs_and_deduplicates() {
    let broken = OutputsConfig {
        version: 0,
        outputs: vec![
            OutputDef { id: MAIN_AUDIENCE.into(), name: "Main Hall".into(), kind: OutputKind::Stage, ..OutputDef::default() },
            OutputDef::new("output-3", "Lobby", OutputKind::Audience),
            OutputDef::new("output-3", "Duplicate", OutputKind::Audience),
            OutputDef::new(" ", "Empty", OutputKind::Audience),
        ],
    };
    let fixed = broken.repaired();
    fixed.validate().unwrap();
    assert_eq!(fixed.outputs.len(), 3);
    assert_eq!(fixed.outputs[0].id, MAIN_AUDIENCE);
    assert_eq!(fixed.outputs[0].name, "Main Hall");
    assert_eq!(fixed.outputs[0].kind, OutputKind::Audience);
    assert_eq!(fixed.outputs[1].id, MAIN_STAGE);
    assert_eq!(fixed.outputs[2].id, "output-3");
}

#[test]
fn validation_rejects_bad_masks_walls_and_geometry() {
    let mut output = OutputDef::new(MAIN_AUDIENCE, "Projection", OutputKind::Audience);
    output.inset = 40.0;
    assert!(output.validate().is_err());
    output.inset = 5.0;
    output.mask = OutputMask { shape: MaskShape::Arch, feather: 0.8, ..OutputMask::default() };
    assert!(output.validate().is_err());
    output.mask = OutputMask { shape: MaskShape::Rounded, feather: 0.1, top: 0.45, bottom: 0.45, ..OutputMask::default() };
    assert!(output.validate().is_err());
    output.mask = OutputMask::default();
    output.wall = Some(OutputWall { columns: 2, rows: 1, column: 2, row: 0, overlap: 0.1, gamma: 2.2 });
    assert!(output.validate().is_err());
    output.wall = Some(OutputWall { columns: 2, rows: 1, column: 1, row: 0, overlap: 0.15, gamma: 2.2 });
    output.validate().unwrap();

    assert!(OutputGeometry { x: 0, y: 0, width: 32, height: 720 }.validate().is_err());
    assert!(OutputGeometry { x: 1920, y: 0, width: 1280, height: 720 }.validate().is_ok());
}

#[test]
fn outputs_config_round_trips_json() {
    let mut config = OutputsConfig::default();
    config.add(OutputKind::LowerThird).unwrap();
    let json = serde_json::to_string(&config).unwrap();
    let decoded: OutputsConfig = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, config);
}

#[test]
fn feeds_are_windowless_outputs_with_a_size_per_role() {
    let mut config = OutputsConfig::default();
    let lower = config.add_feed(OutputKind::LowerThird).unwrap().clone();
    assert_eq!(lower.name, "Lower third feed");
    assert!(lower.is_windowless());
    let feed = lower.feed.as_ref().unwrap();
    assert_eq!((feed.width, feed.height, feed.fps), (1920, 360, 30));
    assert!(feed.is_transparent() && feed.straight_alpha);
    assert_eq!(lower.look.as_deref(), Some("lower-third"));
    let second = config.add_feed(OutputKind::LowerThird).unwrap().clone();
    assert_eq!(second.name, "Lower third feed 2");
    assert_eq!(config.feeds().count(), 2);
    config.validate().unwrap();
}

#[test]
fn a_window_output_never_turns_into_a_feed_or_back() {
    let mut config = OutputsConfig::default();
    let screen = config.add(OutputKind::Audience).unwrap().clone();
    let as_feed = OutputDef { feed: Some(FeedDef::default()), ..screen.clone() };
    assert!(config.replace(as_feed).is_err());
    let feed = config.add_feed(OutputKind::Audience).unwrap().clone();
    assert!(config.replace(OutputDef { feed: None, ..feed }).is_err());
    assert!(config.replace(OutputDef { name: "Hall".into(), ..screen }).is_ok());
}

#[test]
fn the_built_in_outputs_keep_their_windows() {
    let mut config = OutputsConfig::default();
    config.outputs[0].feed = Some(FeedDef::default());
    assert!(config.validate().is_err());
    assert!(config.repaired().outputs[0].feed.is_none());
}

#[test]
fn feed_settings_are_checked() {
    let ok = FeedDef::default();
    ok.validate().unwrap();
    assert!(FeedDef { width: 1921, ..ok.clone() }.validate().is_err());
    assert!(FeedDef { width: 32, ..ok.clone() }.validate().is_err());
    assert!(FeedDef { height: 4320, ..ok.clone() }.validate().is_err());
    assert!(FeedDef { fps: 120, ..ok.clone() }.validate().is_err());
    assert!(FeedDef { color: "green".into(), ..ok.clone() }.validate().is_err());
    assert!(FeedDef { ndi: Some(NdiDef { name: "a\nb".into(), key_source: false }), ..ok.clone() }.validate().is_err());
    assert_eq!(FeedDef { backdrop: Backdrop::Chroma, color: "#0000ff".into(), ..ok.clone() }.backdrop_rgba(), [0, 0, 255, 255]);
    assert_eq!(ok.backdrop_rgba(), [0, 0, 0, 0]);
    assert_eq!(parse_hex_color("#a0B1c2"), Some([0xa0, 0xb1, 0xc2]));
    assert_eq!(parse_hex_color("a0b1c2"), None);
    assert_eq!(parse_hex_color("#é0b1c"), None);
}

#[test]
fn sharing_and_text_files_need_their_details() {
    assert!(ShareDef { key: String::new() }.validate().is_err());
    assert!(ShareDef { key: "abcdefghijklmnop".into() }.validate().is_ok());
    assert!(ShareDef { key: "abcdefghijklmno!".into() }.validate().is_err());
    assert!(TextFileDef::default().validate().is_ok());
    assert!(TextFileDef { path: "a\0b".into(), format: TextFormat::Text }.validate().is_err());
    assert!(TextFileDef { path: "/tmp/now.txt".into(), format: TextFormat::Subtitles }.validate().is_ok());
}

#[test]
fn old_files_without_the_new_fields_still_load_and_stay_unchanged() {
    let json = serde_json::json!({ "id": "output-3", "name": "Hall", "kind": "audience" });
    let def: OutputDef = serde_json::from_value(json).unwrap();
    assert!(def.feed.is_none() && def.share.is_none() && def.text_file.is_none());
    let written = serde_json::to_value(&def).unwrap();
    assert!(written.get("feed").is_none() && written.get("share").is_none() && written.get("textFile").is_none());
}
