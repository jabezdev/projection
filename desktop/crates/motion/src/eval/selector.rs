use super::selector_shape::{ease, shape_value};
use crate::frame::GlyphUnits;
use crate::model::{RangeBasis, RangeSelector, SelectorShape};

fn shuffle(count: usize, seed: u32) -> Vec<usize> {
    let mut order: Vec<usize> = (0..count).collect();
    let mut state = seed.wrapping_mul(2654435761).wrapping_add(0x9E3779B9) | 1;
    for i in (1..count).rev() {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        order.swap(i, state as usize % (i + 1));
    }
    order
}

pub fn unit_map(basis: RangeBasis, units: &GlyphUnits) -> (Vec<Option<usize>>, usize) {
    let n = units.glyph_count;
    let space = |g: usize| units.is_space.get(g).copied().unwrap_or(false);
    let at = |v: &Vec<usize>, g: usize| v.get(g).copied().unwrap_or(g);
    let mut map: Vec<Option<usize>> = Vec::with_capacity(n);
    match basis {
        RangeBasis::Chars => map.extend((0..n).map(|g| Some(at(&units.char_of_glyph, g)))),
        RangeBasis::Words => map.extend((0..n).map(|g| Some(at(&units.word_of_glyph, g)))),
        RangeBasis::Lines => map.extend((0..n).map(|g| Some(at(&units.line_of_glyph, g)))),
        RangeBasis::CharsNoSpaces => {
            let mut next = 0;
            for g in 0..n {
                if space(g) {
                    map.push(None);
                } else {
                    map.push(Some(next));
                    next += 1;
                }
            }
        }
    }
    let count = map.iter().flatten().copied().max().map_or(0, |m| m + 1);
    (map, count)
}

pub struct Resolved {
    pub start: f32,
    pub end: f32,
    pub offset: f32,
    pub amount: f32,
}

pub fn coverage(sel: &RangeSelector, r: &Resolved, unit: usize, count: usize, order: &[usize]) -> f32 {
    if count == 0 {
        return 0.0;
    }
    let slot = order.get(unit).copied().unwrap_or(unit);
    let (a, b) = (r.start.min(r.end) / 100.0 + r.offset / 100.0, r.start.max(r.end) / 100.0 + r.offset / 100.0);
    let width = 1.0 / count as f32;
    let lo = slot as f32 * width;
    let hi = lo + width;
    let raw = if sel.shape == SelectorShape::Square {
        let overlap = (hi.min(b) - lo.max(a)).max(0.0);
        overlap / width
    } else {
        let span = (b - a).max(1e-6);
        let centre = (lo + hi) * 0.5;
        if centre < a || centre > b {
            0.0
        } else {
            shape_value(sel.shape, (centre - a) / span)
        }
    };
    ease(raw, sel.ease_high, sel.ease_low) * (r.amount / 100.0)
}

pub fn order_for(sel: &RangeSelector, count: usize) -> Vec<usize> {
    if sel.randomize {
        shuffle(count, sel.seed)
    } else {
        (0..count).collect()
    }
}
