use crate::*;

#[test]
fn templates_round_trip_through_json() {
    let mut template = MotionTemplate { id: "t".into(), name: "Rise".into(), duration_in: 0.5, duration_out: 0.3, ..Default::default() };
    let mut layer = Layer::new("a", "Line", LayerKind::Text { field: "line".into(), font: "Geist".into(), size: 64.0, weight: 700, italic: false, color: Prop::Static([1.0; 4]), align: TextAlign::Center, vertical: TextVertical::Middle, line_height: 1.2, tracking: Prop::Static(0.0), box_width: None });
    layer.transform.position = Prop::Animated(vec![
        Keyframe { t: 0.0, value: [0.0, 40.0], ease: Ease::Bezier { out_x: 0.2, out_y: 0.0, in_x: 0.0, in_y: 1.0 } },
        Keyframe { t: 0.5, value: [0.0, 0.0], ease: Ease::Hold },
    ]);
    template.layers.push(layer);
    let json = serde_json::to_string(&template).unwrap();
    assert_eq!(serde_json::from_str::<MotionTemplate>(&json).unwrap(), template);
}

#[test]
fn playhead_maps_regions_onto_the_template_axis() {
    let template = MotionTemplate { duration_in: 1.0, duration_out: 0.5, duration_update: 0.25, ..Default::default() };
    assert_eq!(Playhead::new(Region::In, 0.4).template_time(&template), 0.4);
    assert_eq!(Playhead::new(Region::Hold, 9.0).template_time(&template), 1.0);
    assert_eq!(Playhead::new(Region::Out, 0.25).template_time(&template), 1.25);
    assert_eq!(Playhead::new(Region::Update, 0.1).template_time(&template), 1.6);
}

#[test]
fn bezier_ease_hits_its_endpoints() {
    for (a, b, c, d) in [(0.25, 0.1, 0.25, 1.0), (0.0, 0.0, 1.0, 1.0), (0.42, 0.0, 0.58, 1.0)] {
        assert!((crate::eval::bezier::solve(a, b, c, d, 0.0)).abs() < 1e-4);
        assert!((crate::eval::bezier::solve(a, b, c, d, 1.0) - 1.0).abs() < 1e-4);
    }
}

#[test]
fn an_animated_prop_without_keyframes_samples_to_default() {
    let prop: Prop<f32> = Prop::Animated(Vec::new());
    assert_eq!(crate::eval::sample::sample(&prop, 0.3), 0.0);
}

#[test]
fn a_full_range_selector_covers_every_unit() {
    use crate::eval::animators::selector::{coverage, order_for, Resolved};
    let selector = RangeSelector::default();
    let resolved = Resolved { start: 0.0, end: 100.0, offset: 0.0, amount: 100.0 };
    let order = order_for(&selector, 4);
    for unit in 0..4 {
        assert!(coverage(&selector, &resolved, unit, 4, &order) > 0.0);
    }
    let none = Resolved { start: 0.0, end: 0.0, offset: 0.0, amount: 100.0 };
    assert_eq!(coverage(&selector, &none, 3, 4, &order), 0.0);
}

#[test]
fn every_preset_evaluates_at_several_times() {
    let units = |_: &str| None;
    for template in presets::all() {
        let fields = template.fields.iter().map(|f| (f.key.clone(), f.default.clone())).collect();
        for region in [Region::In, Region::Hold, Region::Out, Region::Update] {
            for time in [0.0, 0.1, 0.5, 2.0] {
                let frame = evaluate(&template, &Playhead::new(region, time), &fields, &units);
                if region == Region::Hold {
                    assert!(!frame.layers.is_empty(), "{} has no layers while held", template.id);
                }
            }
        }
    }
}

#[test]
fn hidden_layers_are_skipped() {
    let mut template = MotionTemplate::default();
    let mut layer = Layer::new("a", "A", LayerKind::Text { field: "line".into(), font: "Geist".into(), size: 10.0, weight: 400, italic: false, color: Prop::Static([1.0; 4]), align: TextAlign::Center, vertical: TextVertical::Middle, line_height: 1.2, tracking: Prop::Static(0.0), box_width: None });
    layer.hidden = true;
    template.layers.push(layer);
    let frame = evaluate(&template, &Playhead::new(Region::Hold, 0.0), &Default::default(), &|_| None);
    assert!(frame.layers.is_empty());
}
