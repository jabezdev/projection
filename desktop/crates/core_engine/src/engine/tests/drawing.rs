use super::*;
use protocol::{Drawing, PenKind, Stroke};

fn drawing() -> Drawing {
    Drawing { strokes: vec![Stroke { kind: PenKind::Pen, color: "#ffd400".into(), points: vec![[100, 100], [900, 400]] }], spotlight: Some([5_000, 5_000]) }
}

fn shown(h: &Harness) -> Drawing {
    h.engine.snapshot().program_state.drawing.clone()
}

#[test]
fn a_drawing_stays_until_the_slide_changes() {
    let mut h = setup();
    h.load();
    h.send(EngineCommand::Cue { item_id: "10".into(), index: 0 });
    h.send(EngineCommand::SetDrawing { drawing: drawing() });
    assert_eq!(shown(&h), drawing());
    h.send(EngineCommand::RefreshService);
    assert_eq!(shown(&h), drawing(), "refreshing the same slide keeps the drawing");
    h.send(EngineCommand::NextStep);
    assert!(shown(&h).is_empty(), "a new slide starts clean");
}

#[test]
fn drawings_are_bounded_and_the_latest_one_wins() {
    let mut h = setup();
    h.send(EngineCommand::SetDrawing { drawing: Drawing { strokes: vec![Stroke { points: vec![[20_000, 1]], ..Default::default() }], spotlight: None } });
    assert_eq!(shown(&h).strokes[0].points[0], [10_000, 1]);
    h.send(EngineCommand::SetDrawing { drawing: Drawing::default() });
    assert!(shown(&h).is_empty());
    let merged = coalesce(vec![EngineInput::Command(EngineCommand::SetDrawing { drawing: drawing() }), EngineInput::Command(EngineCommand::SetDrawing { drawing: Drawing::default() })]);
    assert_eq!(merged.len(), 1);
}
