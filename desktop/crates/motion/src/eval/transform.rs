use std::collections::{HashMap, HashSet};

use super::sample::sample;
use crate::frame::Affine2;
use crate::model::{Layer, Transform};

pub fn mul(p: Affine2, q: Affine2) -> Affine2 {
    Affine2 {
        a: p.a * q.a + p.c * q.b,
        b: p.b * q.a + p.d * q.b,
        c: p.a * q.c + p.c * q.d,
        d: p.b * q.c + p.d * q.d,
        tx: p.a * q.tx + p.c * q.ty + p.tx,
        ty: p.b * q.tx + p.d * q.ty + p.ty,
    }
}

pub fn local(transform: &Transform, t: f32) -> Affine2 {
    let anchor = sample(&transform.anchor, t);
    let position = sample(&transform.position, t);
    let scale = sample(&transform.scale, t);
    let rotation = sample(&transform.rotation, t).to_radians();
    let skew = sample(&transform.skew, t).to_radians().tan();
    let translate = Affine2 { tx: position[0], ty: position[1], ..Affine2::IDENTITY };
    let rotate = Affine2 { a: rotation.cos(), b: rotation.sin(), c: -rotation.sin(), d: rotation.cos(), tx: 0.0, ty: 0.0 };
    let shear = Affine2 { c: skew, ..Affine2::IDENTITY };
    let scaling = Affine2 { a: scale[0], d: scale[1], ..Affine2::IDENTITY };
    let origin = Affine2 { tx: -anchor[0], ty: -anchor[1], ..Affine2::IDENTITY };
    mul(mul(mul(mul(translate, rotate), shear), scaling), origin)
}

pub fn world(layer: &Layer, by_id: &HashMap<&str, &Layer>, t: f32) -> Affine2 {
    let mut chain = vec![layer];
    let mut seen: HashSet<&str> = HashSet::from([layer.id.as_str()]);
    let mut cursor = layer;
    while let Some(parent) = cursor.parent.as_deref().and_then(|id| by_id.get(id)) {
        if !seen.insert(parent.id.as_str()) {
            break;
        }
        chain.push(parent);
        cursor = parent;
    }
    chain.iter().rev().fold(Affine2::IDENTITY, |acc, l| mul(acc, local(&l.transform, t)))
}
