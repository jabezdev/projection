use crate::paint::{css_color, Rgba};

pub(super) const UI_FONT: &str = "Geist";

pub(super) fn rgb(hex: &str) -> Rgba {
    css_color(hex, [1.0, 0.0, 1.0, 1.0])
}

pub(super) fn saturate(c: Rgba, s: f32) -> Rgba {
    let [r, g, b, a] = c;
    [
        (0.213 + 0.787 * s) * r + (0.715 - 0.715 * s) * g + (0.072 - 0.072 * s) * b,
        (0.213 - 0.213 * s) * r + (0.715 + 0.285 * s) * g + (0.072 - 0.072 * s) * b,
        (0.213 - 0.213 * s) * r + (0.715 - 0.715 * s) * g + (0.072 + 0.928 * s) * b,
        a,
    ]
}

pub(super) fn mix(a: Rgba, p: f32, b: Rgba) -> Rgba {
    [a[0] * p + b[0] * (1.0 - p), a[1] * p + b[1] * (1.0 - p), a[2] * p + b[2] * (1.0 - p), 1.0]
}

pub(super) const BACKGROUND: &str = "#07090b";
pub(super) const BAR: &str = "#11161b";
pub(super) const SEAM: &str = "#232b33";
pub(super) const ACTIVE_FILL: &str = "#18202a";
pub(super) const PAST: &str = "#3a424a";
pub(super) const UPCOMING: &str = "#8a96a1";
pub(super) const NEXT: &str = "#d2d9df";
pub(super) const INK: &str = "#0a0c0f";
pub(super) const WARN: &str = "#ff8a1f";
pub(super) const OVER: &str = "#d7263d";
pub(super) const CHORD: &str = "#f0c453";
pub(super) const NOTE: &str = "#64c7d6";
