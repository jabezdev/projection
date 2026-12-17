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
