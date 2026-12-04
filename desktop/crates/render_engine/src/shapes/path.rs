use lyon::math::point;
use lyon::path::Path;

const KAPPA: f32 = 0.552_284_75;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PathPoint {
    pub pos: [f32; 2],
    pub in_tangent: [f32; 2],
    pub out_tangent: [f32; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub enum ShapeGeom {
    Rect { w: f32, h: f32, radius: f32 },
    Ellipse { w: f32, h: f32 },
    Path { points: Vec<PathPoint>, closed: bool },
}

fn corner(pos: [f32; 2], in_t: [f32; 2], out_t: [f32; 2]) -> PathPoint {
    PathPoint { pos, in_tangent: in_t, out_tangent: out_t }
}

fn rect_points(w: f32, h: f32, radius: f32) -> Vec<PathPoint> {
    let (hw, hh) = (w.abs() / 2.0, h.abs() / 2.0);
    let r = radius.clamp(0.0, hw.min(hh));
    if r <= 0.0 {
        let z = [0.0, 0.0];
        return vec![corner([-hw, -hh], z, z), corner([hw, -hh], z, z), corner([hw, hh], z, z), corner([-hw, hh], z, z)];
    }
    let k = r * KAPPA;
    vec![
        corner([-hw + r, -hh], [-k, 0.0], [0.0, 0.0]),
        corner([hw - r, -hh], [0.0, 0.0], [k, 0.0]),
        corner([hw, -hh + r], [0.0, -k], [0.0, 0.0]),
        corner([hw, hh - r], [0.0, 0.0], [0.0, k]),
        corner([hw - r, hh], [k, 0.0], [0.0, 0.0]),
        corner([-hw + r, hh], [0.0, 0.0], [-k, 0.0]),
        corner([-hw, hh - r], [0.0, k], [0.0, 0.0]),
        corner([-hw, -hh + r], [0.0, 0.0], [0.0, -k]),
    ]
}

fn ellipse_points(w: f32, h: f32) -> Vec<PathPoint> {
    let (rx, ry) = (w.abs() / 2.0, h.abs() / 2.0);
    let (kx, ky) = (rx * KAPPA, ry * KAPPA);
    vec![
        corner([0.0, -ry], [-kx, 0.0], [kx, 0.0]),
        corner([rx, 0.0], [0.0, -ky], [0.0, ky]),
        corner([0.0, ry], [kx, 0.0], [-kx, 0.0]),
        corner([-rx, 0.0], [0.0, ky], [0.0, -ky]),
    ]
}

fn signed_area(points: &[PathPoint]) -> f32 {
    let n = points.len();
    (0..n).map(|i| {
        let (a, b) = (points[i].pos, points[(i + 1) % n].pos);
        a[0] * b[1] - b[0] * a[1]
    }).sum()
}

fn reversed(points: &[PathPoint]) -> Vec<PathPoint> {
    points.iter().rev().map(|p| PathPoint { pos: p.pos, in_tangent: p.out_tangent, out_tangent: p.in_tangent }).collect()
}

impl ShapeGeom {
    pub fn is_closed(&self) -> bool {
        match self {
            ShapeGeom::Path { closed, .. } => *closed,
            _ => true,
        }
    }

    fn raw_points(&self) -> Vec<PathPoint> {
        match self {
            ShapeGeom::Rect { w, h, radius } => rect_points(*w, *h, *radius),
            ShapeGeom::Ellipse { w, h } => ellipse_points(*w, *h),
            ShapeGeom::Path { points, .. } => points.clone(),
        }
    }

    pub fn oriented_points(&self) -> Vec<PathPoint> {
        let points = self.raw_points();
        if self.is_closed() && signed_area(&points) < 0.0 {
            reversed(&points)
        } else {
            points
        }
    }

    pub fn to_lyon(&self) -> Path {
        let points = self.oriented_points();
        let closed = self.is_closed();
        let mut builder = Path::builder();
        let Some(first) = points.first() else { return builder.build() };
        builder.begin(point(first.pos[0], first.pos[1]));
        let segment = |builder: &mut lyon::path::path::Builder, a: &PathPoint, b: &PathPoint| {
            builder.cubic_bezier_to(
                point(a.pos[0] + a.out_tangent[0], a.pos[1] + a.out_tangent[1]),
                point(b.pos[0] + b.in_tangent[0], b.pos[1] + b.in_tangent[1]),
                point(b.pos[0], b.pos[1]),
            );
        };
        for pair in points.windows(2) {
            segment(&mut builder, &pair[0], &pair[1]);
        }
        if closed && points.len() > 1 {
            segment(&mut builder, &points[points.len() - 1], &points[0]);
        }
        builder.end(closed);
        builder.build()
    }
}
