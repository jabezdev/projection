use std::collections::HashMap;

use crate::frame::{GlyphUnits, MotionFrame};
use crate::model::{MotionTemplate, Region};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Playhead {
    pub region: Region,
    pub local_time: f32,
}

impl Playhead {
    pub fn new(region: Region, local_time: f32) -> Self {
        Self { region, local_time: local_time.max(0.0) }
    }

    pub fn template_time(&self, template: &MotionTemplate) -> f32 {
        match self.region {
            Region::In => self.local_time.min(template.duration_in),
            Region::Hold => template.duration_in,
            Region::Out => template.duration_in + self.local_time.min(template.duration_out),
            Region::Update => template.duration_in + template.duration_out + self.local_time.min(template.duration_update),
        }
    }
}

pub fn evaluate(
    template: &MotionTemplate,
    playhead: &Playhead,
    fields: &HashMap<String, String>,
    units: &dyn Fn(&str) -> Option<GlyphUnits>,
) -> MotionFrame {
    crate::eval::evaluate(template, playhead, fields, units)
}
