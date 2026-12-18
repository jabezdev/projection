use std::collections::HashMap;

use super::*;
use crate::{OutputDef, OutputKind, MAIN_AUDIENCE, MAIN_STAGE};

#[test]
fn defaults_are_valid_and_round_trip() {
    let config = OverlaysConfig::default();
    config.validate().unwrap();
    let json = serde_json::to_string(&config).unwrap();
    let back: OverlaysConfig = serde_json::from_str(&json).unwrap();
    assert_eq!(back, config);
    assert!(back.templates.len() >= 4);
    assert!(back.props.len() >= 4);
    assert_eq!(back.announcements.len(), 1);
}

#[test]
fn token_extraction_and_substitution_handle_braces_and_openlp_placeholders() {
    assert_eq!(extract_tokens("Parent of child #{code}, room {room} (#{code})"), vec!["code", "room"]);
    assert_eq!(extract_tokens("Car <> headlights are on"), vec!["value"]);
    let values = HashMap::from([("code".into(), "42".into()), ("room".into(), "B".into())]);
    assert_eq!(fill_template("Parent of child #{code}, room {room}", &values), "Parent of child #42, room B");
    let openlp = HashMap::from([("value".into(), "ABC-123".into())]);
    assert_eq!(fill_template("Car <> headlights are on", &openlp), "Car ABC-123 headlights are on");
}

#[test]
fn targets_route_audience_lower_third_stage_and_explicit_outputs() {
    let main = OutputDef::new(MAIN_AUDIENCE, "Projection", OutputKind::Audience);
    let stage = OutputDef::new(MAIN_STAGE, "Confidence", OutputKind::Stage);
    let lt = OutputDef::new("output-3", "Lower third", OutputKind::LowerThird);
    let lobby = OutputDef::new("output-4", "Lobby", OutputKind::Audience);

    assert!(OverlayTargets::AudienceOnly.matches(&main));
    assert!(OverlayTargets::AudienceOnly.matches(&lobby));
    assert!(!OverlayTargets::AudienceOnly.matches(&lt));
    assert!(!OverlayTargets::AudienceOnly.matches(&stage));

    assert!(OverlayTargets::AllAudience.matches(&lt));
    assert!(!OverlayTargets::AllAudience.matches(&stage));

    assert!(OverlayTargets::AllOutputs.matches(&stage));

    let lobby_only = OverlayTargets::Selected(vec!["output-4".into()]);
    assert!(lobby_only.matches(&lobby));
    assert!(!lobby_only.matches(&main));
}

#[test]
fn history_deduplicates_and_caps_at_max() {
    let mut config = OverlaysConfig::default();
    for i in 0..25 {
        config.record_history(MessageHistoryEntry { text: format!("Call #{i}"), sent_at_ms: i as i64, ..Default::default() });
    }
    assert_eq!(config.history.len(), MAX_HISTORY);
    assert_eq!(config.history[0].text, "Call #24");
    config.record_history(MessageHistoryEntry { text: "Call #20".into(), sent_at_ms: 99, ..Default::default() });
    assert_eq!(config.history[0].text, "Call #20");
    assert_eq!(config.history.iter().filter(|h| h.text == "Call #20").count(), 1);
}

#[test]
fn validation_rejects_invalid_values() {
    let mut bad = OverlaysConfig::default();
    bad.logo.scale_pct = 200.0;
    assert!(bad.validate().is_err());

    let mut bad_loop = OverlaysConfig::default();
    bad_loop.announcements[0].interval_secs = 1;
    assert!(bad_loop.validate().is_err());

    let mut bad_prop = OverlaysConfig::default();
    bad_prop.props[0].margin_x = 80.0;
    assert!(bad_prop.validate().is_err());
}
