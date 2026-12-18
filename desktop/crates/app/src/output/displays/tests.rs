use std::collections::{BTreeMap, BTreeSet};

use super::hotplug::reconcile_hotplug;
use super::*;

fn display(name: &str, x: i32) -> OutputRoute {
    OutputRoute {
        name: Some(name.into()),
        x,
        y: 0,
        width: 1920,
        height: 1080,
        fullscreen: true,
        size: None,
        aspect: None,
        device: None,
        geometry: None,
        decorations: false,
        allow_operator_fullscreen: false,
    }
}

#[test]
fn follows_a_windows_display_renumbered_after_replugging() {
    let mut projector = display(r"\\.\DISPLAY2", 1920);
    projector.device = Some("projector-path".into());
    let mut renumbered = display(r"\\.\DISPLAY3", 1920);
    renumbered.device = projector.device.clone();
    assert_eq!(matching_route(&projector, &[display(r"\\.\DISPLAY2", 1920), renumbered]), Some(1));
}

#[test]
fn a_disconnected_device_does_not_use_another_monitors_recycled_number() {
    let mut projector = display(r"\\.\DISPLAY2", 1920);
    projector.device = Some("projector-path".into());
    let mut replacement = display(r"\\.\DISPLAY2", 1920);
    replacement.device = Some("operator-monitor-path".into());
    assert_eq!(matching_route(&projector, &[replacement]), None);
    assert_eq!(matching_route(&projector, &[display(r"\\.\DISPLAY2", 1920)]), Some(0));
}

#[test]
fn restores_named_display_after_enumeration_or_position_changes() {
    let audience = display("HDMI-A-1", 1920);
    assert_eq!(matching_route(&audience, &[audience.clone(), display("eDP-1", 0)]), Some(0));
    assert_eq!(matching_route(&audience, &[display("eDP-1", 0), display("HDMI-A-1", 0)]), Some(1));
}

#[test]
fn missing_or_ambiguous_display_does_not_redirect_output() {
    let audience = display("HDMI-A-1", 1920);
    assert_eq!(matching_route(&audience, &[display("eDP-1", 0)]), None);
    assert_eq!(matching_route(&audience, &[display("HDMI-A-1", 0), display("HDMI-A-1", 3840)]), None);
}

#[test]
fn saved_routes_preserve_separate_fullscreen_choices() {
    let audience = display("HDMI-A-1", 1920);
    let mut confidence = display("DP-1", -1920);
    confidence.fullscreen = false;
    let routes = BTreeMap::from([("projection", audience), ("confidence", confidence)]);
    let loaded: BTreeMap<String, OutputRoute> = serde_json::from_slice(&serde_json::to_vec(&routes).unwrap()).unwrap();
    assert!(loaded["projection"].fullscreen);
    assert!(!loaded["confidence"].fullscreen);
    assert_eq!(loaded["confidence"].name.as_deref(), Some("DP-1"));
}

#[test]
fn routes_saved_by_older_versions_still_load() {
    let route: OutputRoute = serde_json::from_str(r#"{"name":"HDMI-A-1","x":0,"y":0,"width":1920,"height":1080,"fullscreen":false,"enabled":false}"#).unwrap();
    assert!(!route.fullscreen);
    assert_eq!((route.size, route.aspect, route.geometry), (None, None, None));
}

#[test]
fn default_displays_avoid_the_operator_screen() {
    assert_eq!((default_monitor(0, Some(0), 3), default_monitor(1, Some(0), 3)), (1, 2));
    assert_eq!((default_monitor(0, Some(1), 2), default_monitor(1, Some(1), 2)), (0, 1));
    assert_eq!((default_monitor(0, Some(0), 1), default_monitor(1, None, 1)), (0, 0));
}

#[test]
fn single_monitor_fallback_protects_the_operator_screen_unless_explicitly_allowed() {
    let mut route = display("eDP-1", 0);
    assert!(is_single_monitor_fallback(&route, 0, Some(0), 1));
    assert!(is_single_monitor_fallback(&route, 0, Some(0), 2));
    assert!(!is_single_monitor_fallback(&route, 1, Some(0), 2));
    route.allow_operator_fullscreen = true;
    assert!(!is_single_monitor_fallback(&route, 0, Some(0), 1));
    route.allow_operator_fullscreen = false;
    route.geometry = Some(protocol::OutputGeometry { x: 0, y: 0, width: 800, height: 600 });
    assert!(!is_single_monitor_fallback(&route, 0, Some(0), 1));
}

#[test]
fn hotplug_suspends_disconnected_live_outputs_and_restores_them_on_replug() {
    let mut projector = display("HDMI-A-1", 1920);
    projector.device = Some("edid-projector".into());
    let mut operator = display("eDP-1", 0);
    operator.device = Some("edid-laptop".into());

    let ids = vec!["projection".into(), "confidence".into()];
    let saved = BTreeMap::from([("projection".into(), projector.clone())]);
    let shown = BTreeSet::from(["projection".into()]);
    let empty = BTreeSet::new();

    let unplugged = reconcile_hotplug(&ids, &saved, &shown, &empty, &[operator.clone()]);
    assert_eq!(unplugged.disconnected, vec!["projection"]);
    assert!(unplugged.reconnected.is_empty());

    let suspended = BTreeSet::from(["projection".into()]);
    let replugged = reconcile_hotplug(&ids, &saved, &empty, &suspended, &[operator, projector]);
    assert!(replugged.disconnected.is_empty());
    assert_eq!(replugged.reconnected, vec!["projection"]);
}
