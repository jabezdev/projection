use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use lyon::tessellation::{
    BuffersBuilder, FillOptions, FillTessellator, FillVertex, LineJoin, Side, StrokeOptions, StrokeTessellator, StrokeVertex,
    VertexBuffers,
};

use super::path::ShapeGeom;

const CACHE_LIMIT: usize = 256;

#[derive(Debug, Clone, Copy)]
pub struct MeshVertex {
    pub pos: [f32; 2],
    pub normal: [f32; 2],
    pub side: f32,
}

#[derive(Debug, Default)]
pub struct Mesh {
    pub vertices: Vec<MeshVertex>,
    pub indices: Vec<u32>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Kind {
    Fill,
    Outline,
}

#[derive(Default)]
pub struct Tessellator {
    cache: HashMap<u64, Arc<Mesh>>,
}

fn hash_geom(geom: &ShapeGeom, kind: Kind, tolerance: f32) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    kind.hash(&mut hasher);
    tolerance.to_bits().hash(&mut hasher);
    match geom {
        ShapeGeom::Rect { w, h, radius } => {
            0u8.hash(&mut hasher);
            [w, h, radius].iter().for_each(|v| v.to_bits().hash(&mut hasher));
        }
        ShapeGeom::Ellipse { w, h } => {
            1u8.hash(&mut hasher);
            [w, h].iter().for_each(|v| v.to_bits().hash(&mut hasher));
        }
        ShapeGeom::Path { points, closed } => {
            2u8.hash(&mut hasher);
            closed.hash(&mut hasher);
            for p in points {
                p.pos.iter().chain(&p.in_tangent).chain(&p.out_tangent).for_each(|v| v.to_bits().hash(&mut hasher));
            }
        }
    }
    hasher.finish()
}

pub fn tolerance_for(scale: f32) -> f32 {
    let wanted = (0.2 / scale.max(1e-4)).clamp(0.001, 8.0);
    2f32.powf(wanted.log2().round())
}

fn fill_mesh(geom: &ShapeGeom, tolerance: f32) -> Mesh {
    let mut buffers: VertexBuffers<MeshVertex, u32> = VertexBuffers::new();
    let path = geom.to_lyon();
    let result = FillTessellator::new().tessellate_path(
        &path,
        &FillOptions::tolerance(tolerance),
        &mut BuffersBuilder::new(&mut buffers, |v: FillVertex| {
            let p = v.position();
            MeshVertex { pos: [p.x, p.y], normal: [0.0, 0.0], side: 0.0 }
        }),
    );
    if let Err(error) = result {
        log::warn!("Shape fill tessellation failed: {error:?}");
    }
    Mesh { vertices: buffers.vertices, indices: buffers.indices }
}

fn outline_mesh(geom: &ShapeGeom, tolerance: f32) -> Mesh {
    let mut buffers: VertexBuffers<MeshVertex, u32> = VertexBuffers::new();
    let path = geom.to_lyon();
    let options = StrokeOptions::tolerance(tolerance).with_line_width(2.0).with_line_join(LineJoin::Round);
    let result = StrokeTessellator::new().tessellate_path(
        &path,
        &options,
        &mut BuffersBuilder::new(&mut buffers, |v: StrokeVertex| {
            let p = v.position_on_path();
            let n = v.normal();
            let side = if v.side() == Side::Positive { 1.0 } else { -1.0 };
            MeshVertex { pos: [p.x, p.y], normal: [n.x, n.y], side }
        }),
    );
    if let Err(error) = result {
        log::warn!("Shape stroke tessellation failed: {error:?}");
    }
    Mesh { vertices: buffers.vertices, indices: buffers.indices }
}

impl Tessellator {
    fn get(&mut self, geom: &ShapeGeom, kind: Kind, tolerance: f32) -> Arc<Mesh> {
        let key = hash_geom(geom, kind, tolerance);
        if let Some(mesh) = self.cache.get(&key) {
            return mesh.clone();
        }
        if self.cache.len() >= CACHE_LIMIT {
            self.cache.clear();
        }
        let mesh = Arc::new(match kind {
            Kind::Fill => fill_mesh(geom, tolerance),
            Kind::Outline => outline_mesh(geom, tolerance),
        });
        self.cache.insert(key, mesh.clone());
        mesh
    }

    pub fn fill(&mut self, geom: &ShapeGeom, tolerance: f32) -> Arc<Mesh> {
        self.get(geom, Kind::Fill, tolerance)
    }

    pub fn outline(&mut self, geom: &ShapeGeom, tolerance: f32) -> Arc<Mesh> {
        self.get(geom, Kind::Outline, tolerance)
    }
}
