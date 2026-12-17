use std::collections::BTreeMap;

use super::*;
use crate::model::LookChanges;
use crate::OutputConfig;

fn changes(pairs: &[(&str, &str)]) -> LookChanges {
    pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn vars(pairs: &[(&str, &str)]) -> Vars {
    pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

#[test]
fn tokens_use_their_value_then_the_fallback() {
    let v = vars(&[("song.title", "Amazing Grace"), ("song.ccli", "")]);
    assert_eq!(expand("Now: {song.title}", &v), "Now: Amazing Grace");
    assert_eq!(expand("CCLI {song.ccli|none}", &v), "CCLI none");
    assert_eq!(expand("{next.slide|}", &v), "");
}

#[test]
fn unknown_tokens_and_stray_braces_stay_as_typed() {
    let v = vars(&[("date", "Sunday")]);
    assert_eq!(expand("{typo} {date} {not a key} {open", &v), "{typo} Sunday {not a key} {open");
}

#[test]
fn known_empty_tokens_vanish() {
    assert_eq!(expand("[{section}]", &vars(&[("section", "")])), "[]");
}

#[test]
fn tokens_are_listed_once_in_order() {
    assert_eq!(tokens_in("{a} and {b|x} and {a} {bad key}"), ["a", "b"]);
}

fn two_boxes() -> Layout {
    Layout {
        kind: LayoutKind::LowerThird,
        elements: vec![
            Element::field_box("a", "Name", (100, 800, 400, 80), "name", "Jane").built(Build::new(BuildKind::Fade, 0, 400)),
            Element::text("b", "Role", (100, 880, 400, 60), "Leader").built(Build::new(BuildKind::SlideUp, 200, 500)),
        ],
        ..Layout::default()
    }
}

#[test]
fn compiling_collects_fields_layers_and_the_longest_build() {
    let t = compile(&OutputConfig::default(), &two_boxes(), "t", "T");
    assert_eq!((t.width, t.height), (1920, 1080));
    assert!((t.duration_in - 0.7).abs() < 1e-6);
    assert_eq!(t.layers.len(), 2);
    assert_eq!(t.fields.iter().map(|f| (f.key.as_str(), f.fixed)).collect::<Vec<_>>(), [("name", false), ("e.b", true)]);
}

#[test]
fn a_filled_text_box_gets_a_background_layer_under_it() {
    let mut layout = two_boxes();
    layout.elements[0].style = changes(&[("boxOpacity", "80"), ("border", "2")]);
    let t = compile(&OutputConfig::default(), &layout, "t", "T");
    assert_eq!(t.layers.iter().map(|l| l.id.as_str()).collect::<Vec<_>>(), ["a.box", "a.text", "b.text"]);
}

#[test]
fn the_cascade_goes_default_then_layout_then_element_then_slide_override() {
    let mut layout = two_boxes();
    layout.style = changes(&[("size", "4"), ("color", "#ff0000")]);
    layout.elements[0].style = changes(&[("size", "5")]);
    let base = OutputConfig::default();
    let first = element_style(&base, &layout, &layout.elements[0]);
    let second = element_style(&base, &layout, &layout.elements[1]);
    assert_eq!((first.size, second.size), (5.0 * 19.2, 4.0 * 19.2));
    assert_eq!(second.color, [1.0, 0.0, 0.0, 1.0]);
    let over = layout.with_overrides(&BTreeMap::from([("b".to_string(), changes(&[("size", "9")]))]));
    assert_eq!(element_style(&base, &over, &over.elements[1]).size, 9.0 * 19.2);
    assert_eq!(element_style(&base, &over, &over.elements[0]).size, 5.0 * 19.2);
}

#[test]
fn values_fill_only_field_boxes() {
    let filled = two_boxes().with_values(&BTreeMap::from([("name".to_string(), "Mark".to_string()), ("e.b".to_string(), "x".to_string())]));
    assert!(matches!(&filled.elements[0].content, ElementContent::Text { text, .. } if text == "Mark"));
    assert!(matches!(&filled.elements[1].content, ElementContent::Text { text, .. } if text == "Leader"));
}

#[test]
fn hidden_elements_are_left_out_and_do_not_lengthen_the_build() {
    let mut layout = two_boxes();
    layout.elements[1].hidden = true;
    let t = compile(&OutputConfig::default(), &layout, "t", "T");
    assert_eq!(t.layers.len(), 1);
    assert!((t.duration_in - 0.4).abs() < 1e-6);
}

#[test]
fn without_builds_a_layout_is_a_cut() {
    let layout = Layout { elements: vec![Element::text("a", "A", (0, 0, 500, 500), "Hi")], ..Layout::default() };
    let t = compile(&OutputConfig::default(), &layout, "t", "T");
    assert_eq!(t.duration_in, 0.0);
}

#[test]
fn qr_and_image_elements_become_image_layers() {
    let layout = Layout {
        elements: vec![
            Element::new("q", "QR", (100, 100, 200, 400), ElementContent::Qr { data: "https://x.org".into() }),
            Element::new("i", "Logo", (500, 100, 200, 200), ElementContent::Image { path: "/a/b.png".into(), fit: ImageFit::Cover }),
        ],
        ..Layout::default()
    };
    let t = compile(&OutputConfig::default(), &layout, "t", "T");
    let srcs: Vec<_> = t.layers.iter().map(|l| match &l.kind { motion::LayerKind::Image { src, w, h, .. } => (src.clone(), *w, *h), _ => panic!() }).collect();
    assert_eq!(srcs[0], ("qr:https://x.org".to_string(), 384.0, 384.0));
    assert_eq!(srcs[1].0, "/a/b.png");
}

#[test]
fn every_starter_compiles_and_survives_a_json_round_trip() {
    let all = starter_layouts();
    assert!(all.len() >= 13);
    for starter in all {
        let json = serde_json::to_string(&starter.layout).unwrap();
        assert_eq!(serde_json::from_str::<Layout>(&json).unwrap(), starter.layout, "{}", starter.id);
        let t = compile(&OutputConfig::default(), &starter.layout, starter.id, starter.name);
        assert!(!t.layers.is_empty(), "{}", starter.id);
        let ids: Vec<_> = t.layers.iter().map(|l| l.id.as_str()).collect();
        assert!(ids.iter().enumerate().all(|(i, id)| !ids[..i].contains(id)), "{} has duplicate layer ids", starter.id);
    }
}

#[test]
fn old_layouts_without_newer_fields_still_load() {
    let layout: Layout = serde_json::from_str(r#"{"elements":[{"id":"a","name":"A","x":0,"y":0,"w":10,"h":10,"content":{"type":"shape"}}]}"#).unwrap();
    assert_eq!((layout.kind, layout.elements[0].opacity), (LayoutKind::Slide, 100));
}

fn song_item(id: &str, title: &str, steps: &[&str]) -> crate::SessionItem {
    let song = crate::LiveSong {
        song_id: "s".into(),
        version_id: "v".into(),
        sections: Vec::new(),
        title: title.into(),
        credits: crate::model::Credits { authors: vec![crate::model::Author { name: "John Newton".into(), role: None }], copyright: Some("Public domain".into()), ccli: Some("22025".into()), publisher: None, year: None },
        cues: Vec::new(),
        look: None,
    };
    crate::SessionItem { id: id.into(), title: Some(title.into()), kind: crate::SessionItemKind::text(steps.iter().map(|s| s.to_string()).collect()), song: Some(song), background: None, layout: None }
}

#[test]
fn program_variables_name_the_service_song_and_neighbouring_slides() {
    let live = crate::LiveService {
        service: crate::model::Service { id: "1".into(), scheduled_at_ms: 0, title: "Sunday".into(), leader: Some("Mark".into()), notes: None, ended_at_ms: None, items: Vec::new() },
        items: vec![song_item("a", "Amazing Grace", &["one", "two", "three"]), song_item("b", "How Great", &["x"])],
    };
    let program = crate::ProgramState { active_item_id: Some("a".into()), next_item_id: Some("b".into()), active_step_index: Some(1), active_text: "two".into(), ..Default::default() };
    let v = program_vars(&program, Some(&live));
    let get = |k: &str| v.get(k).map(String::as_str);
    assert_eq!((get("service.title"), get("service.leader"), get("song.title"), get("song.authors")), (Some("Sunday"), Some("Mark"), Some("Amazing Grace"), Some("John Newton")));
    assert_eq!((get("song.ccli"), get("slide"), get("next.slide"), get("slide.number")), (Some("22025"), Some("two"), Some("three"), Some("2")));
    assert_eq!((get("slide.count"), get("item.number"), get("item.count"), get("next.item")), (Some("3"), Some("1"), Some("2"), Some("How Great")));
}

#[test]
fn without_a_service_only_the_slide_message_and_stage_extras_are_known() {
    let v = program_vars(&crate::ProgramState { active_text: "hi".into(), ..Default::default() }, None);
    assert_eq!(v.keys().map(String::as_str).collect::<Vec<_>>(), ["message", "next.image", "notes", "slide", "slide.image"]);
}

#[test]
fn a_slides_style_override_applies_only_to_that_step_and_a_field_is_picked_for_its_text() {
    let mut layout = two_boxes();
    layout.slide_styles.insert("2".into(), changes(&[("size", "9")]));
    assert_eq!(layout.for_step(Some(2)).style["size"], "9");
    assert!(layout.for_step(Some(1)).style.is_empty());
    assert_eq!(layout.primary_field(), Some("name"));
}
