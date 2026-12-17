#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PostMaskShape {
    #[default]
    None,
    Rounded,
    Ellipse,
    Arch,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PostMask {
    pub shape: PostMaskShape,
    pub feather: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl PostMask {
    pub fn is_empty(&self) -> bool {
        self.shape == PostMaskShape::None
            && self.top <= 0.0
            && self.right <= 0.0
            && self.bottom <= 0.0
            && self.left <= 0.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PostWall {
    pub columns: u32,
    pub rows: u32,
    pub column: u32,
    pub row: u32,
    pub overlap: f32,
    pub gamma: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct OutputTransform {
    pub inset: f32,
    pub mirror: bool,
    pub mask: PostMask,
    pub wall: Option<PostWall>,
}

impl OutputTransform {
    pub fn is_identity(&self) -> bool {
        self.inset <= 0.0 && !self.mirror && self.mask.is_empty() && self.wall.is_none()
    }

    pub fn wall_uv_and_blend(&self) -> ([f32; 4], [f32; 4], f32) {
        let Some(wall) = self.wall else {
            let uv = if self.mirror { [1.0, 0.0, -1.0, 1.0] } else { [0.0, 0.0, 1.0, 1.0] };
            return (uv, [0.0; 4], 2.2);
        };
        let cols = wall.columns.max(1) as f32;
        let rows = wall.rows.max(1) as f32;
        let col = wall.column.min(wall.columns.saturating_sub(1)) as f32;
        let row = wall.row.min(wall.rows.saturating_sub(1)) as f32;
        let overlap = wall.overlap.clamp(0.0, 0.4);
        let step = 1.0 - overlap;
        let total_w = (cols - (cols - 1.0) * overlap).max(1.0);
        let total_h = (rows - (rows - 1.0) * overlap).max(1.0);
        let mut u0 = (col * step) / total_w;
        let mut u_scale = 1.0 / total_w;
        let v0 = (row * step) / total_h;
        let v_scale = 1.0 / total_h;
        if self.mirror {
            u0 += u_scale;
            u_scale = -u_scale;
        }
        let left = if wall.column > 0 { overlap } else { 0.0 };
        let right = if wall.column + 1 < wall.columns { overlap } else { 0.0 };
        let top = if wall.row > 0 { overlap } else { 0.0 };
        let bottom = if wall.row + 1 < wall.rows { overlap } else { 0.0 };
        ([u0, v0, u_scale, v_scale], [left, right, top, bottom], wall.gamma.clamp(1.0, 3.5))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum OverlayPattern {
    #[default]
    None,
    Identify {
        number: u32,
        name: String,
        resolution: String,
    },
    ColorBars,
    Grid {
        name: String,
    },
    SafeArea {
        name: String,
    },
    White,
}

impl OverlayPattern {
    pub fn replaces_scene(&self) -> bool {
        matches!(self, OverlayPattern::ColorBars | OverlayPattern::Grid { .. } | OverlayPattern::SafeArea { .. } | OverlayPattern::White)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wall_slice_accounts_for_overlap_and_interior_edges() {
        let t = OutputTransform {
            wall: Some(PostWall { columns: 2, rows: 1, column: 0, row: 0, overlap: 0.2, gamma: 2.2 }),
            ..Default::default()
        };
        let (uv, blend, gamma) = t.wall_uv_and_blend();
        assert!((uv[0] - 0.0).abs() < 1e-5);
        assert!((uv[2] - 1.0 / 1.8).abs() < 1e-5);
        assert_eq!(blend, [0.0, 0.2, 0.0, 0.0]);
        assert!((gamma - 2.2).abs() < 1e-5);

        let right = OutputTransform {
            wall: Some(PostWall { columns: 2, rows: 1, column: 1, row: 0, overlap: 0.2, gamma: 2.2 }),
            ..Default::default()
        };
        let (ruv, rblend, _) = right.wall_uv_and_blend();
        assert!((ruv[0] - 0.8 / 1.8).abs() < 1e-5);
        assert!((ruv[0] + ruv[2] - 1.0).abs() < 1e-5);
        assert_eq!(rblend, [0.2, 0.0, 0.0, 0.0]);
    }
}
