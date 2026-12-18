use serde::{Deserialize, Serialize};

pub const SPAN: u16 = 10_000;
pub const MAX_STROKES: usize = 48;
pub const MAX_POINTS: usize = 400;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum PenKind {
    #[default]
    Pen,
    Highlight,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct Stroke {
    #[serde(default)]
    pub kind: PenKind,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub points: Vec<[u16; 2]>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct Drawing {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub strokes: Vec<Stroke>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spotlight: Option<[u16; 2]>,
}

impl Drawing {
    pub fn is_empty(&self) -> bool {
        self.strokes.is_empty() && self.spotlight.is_none()
    }

    pub fn bounded(mut self) -> Self {
        self.strokes.retain(|stroke| !stroke.points.is_empty());
        let excess = self.strokes.len().saturating_sub(MAX_STROKES);
        self.strokes.drain(..excess);
        for stroke in &mut self.strokes {
            stroke.points.truncate(MAX_POINTS);
            for point in &mut stroke.points {
                *point = [point[0].min(SPAN), point[1].min(SPAN)];
            }
            stroke.color.truncate(9);
        }
        self.spotlight = self.spotlight.map(|p| [p[0].min(SPAN), p[1].min(SPAN)]);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stroke(points: usize) -> Stroke {
        Stroke { kind: PenKind::Pen, color: "#ffd400".into(), points: (0..points).map(|i| [i as u16, 20_000]).collect() }
    }

    #[test]
    fn a_drawing_is_kept_small_and_inside_the_screen() {
        let drawing = Drawing { strokes: (0..60).map(|_| stroke(MAX_POINTS + 50)).chain([Stroke::default()]).collect(), spotlight: Some([SPAN + 5, 3]) }.bounded();
        assert_eq!(drawing.strokes.len(), MAX_STROKES);
        assert!(drawing.strokes.iter().all(|s| s.points.len() == MAX_POINTS && s.points.iter().all(|p| p[1] == SPAN)));
        assert_eq!(drawing.spotlight, Some([SPAN, 3]));
    }

    #[test]
    fn an_empty_drawing_is_not_sent() {
        assert!(Drawing::default().is_empty());
        assert_eq!(serde_json::to_string(&Drawing::default()).unwrap(), "{}");
        let sent = serde_json::to_string(&Drawing { strokes: vec![stroke(1)], spotlight: None }).unwrap();
        assert!(sent.contains("\"kind\":\"pen\""));
    }
}
