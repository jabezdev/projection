use protocol::{Drawing, PenKind, SPAN};
use render_engine::{css_color, DrawingScene, PenStroke};

const FALLBACK: [f32; 4] = [1.0, 0.83, 0.0, 1.0];

pub fn drawing_scene(drawing: &Drawing) -> DrawingScene {
    let unit = |value: u16| value as f32 / SPAN as f32;
    DrawingScene {
        strokes: drawing
            .strokes
            .iter()
            .map(|stroke| {
                let [r, g, b, _] = css_color(&stroke.color, FALLBACK);
                PenStroke { points: stroke.points.iter().map(|p| [unit(p[0]), unit(p[1])]).collect(), color: [r, g, b], highlight: stroke.kind == PenKind::Highlight }
            })
            .collect(),
        spotlight: drawing.spotlight.map(|p| [unit(p[0]), unit(p[1])]),
    }
}

#[cfg(test)]
mod tests {
    use protocol::Stroke;

    use super::*;

    #[test]
    fn marks_become_screen_fractions_with_their_colour() {
        let drawing = Drawing { strokes: vec![Stroke { kind: PenKind::Highlight, color: "#ff0000".into(), points: vec![[0, 5_000], [SPAN, SPAN]] }], spotlight: Some([2_500, 7_500]) };
        let scene = drawing_scene(&drawing);
        assert_eq!(scene.strokes[0].points, [[0.0, 0.5], [1.0, 1.0]]);
        assert_eq!(scene.strokes[0].color, [1.0, 0.0, 0.0]);
        assert!(scene.strokes[0].highlight);
        assert_eq!(scene.spotlight, Some([0.25, 0.75]));
    }

    #[test]
    fn an_unreadable_colour_falls_back_to_yellow() {
        let drawing = Drawing { strokes: vec![Stroke { color: "nonsense".into(), points: vec![[1, 1]], ..Default::default() }], spotlight: None };
        assert_eq!(drawing_scene(&drawing).strokes[0].color, [1.0, 0.83, 0.0]);
    }
}
