pub(crate) mod animators;
pub(crate) mod bezier;
mod effects;
mod kind;
mod layers;
pub(crate) mod sample;
mod transform;

use std::collections::HashMap;

use crate::frame::{GlyphUnits, MotionFrame};
use crate::model::MotionTemplate;
use crate::Playhead;

pub fn evaluate(
    template: &MotionTemplate,
    playhead: &Playhead,
    fields: &HashMap<String, String>,
    units: &dyn Fn(&str) -> Option<GlyphUnits>,
) -> MotionFrame {
    let t = playhead.template_time(template);
    MotionFrame { width: template.width, height: template.height, layers: layers::frames(template, t, fields, units) }
}
