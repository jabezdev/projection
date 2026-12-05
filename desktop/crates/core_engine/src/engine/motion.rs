use ::motion::{MotionTemplate, Region};
use protocol::MotionState;

use super::*;

const SECOND: f64 = 1000.0;

impl Engine {
    fn template(&self, theme_id: &str) -> Option<&MotionTemplate> {
        self.state.themes.iter().find(|t| t.id == theme_id)?.motion.as_ref()
    }

    fn out_ms(&self, state: &MotionState) -> i64 {
        let own = state.theme_id.as_deref().and_then(|id| self.template(id)).map(|t| t.duration_out as f64 * SECOND).unwrap_or(0.0);
        state.effects.as_ref().and_then(|e| e.out.as_ref()).map(|e| e.ms as i64).unwrap_or(own.round() as i64)
    }

    pub(super) fn show_emphasis(&mut self, item_id: &str, cue_id: &str, ports: &mut Ports) {
        self.fire_emphasis(item_id, cue_id, true, ports);
    }

    pub(super) fn fire_emphasis(&mut self, item_id: &str, cue_id: &str, toggle: bool, ports: &mut Ports) {
        let now_ms = ports.now_ms;
        let Some(cue) = self.state.service.as_ref().and_then(|s| s.cue(item_id, cue_id)).cloned() else { return };
        let program = &self.state.program_state;
        let is_cue = |m: &MotionState| m.cue_id.as_deref() == Some(cue_id) && m.item_id.as_deref() == Some(item_id) && m.showing(now_ms);
        if !program.cleared.graphics {
            if is_cue(&program.motion) {
                if toggle {
                    out(&mut self.state.program_state.motion, now_ms);
                }
                return;
            }
            if let Some(index) = program.layered.iter().position(is_cue) {
                if toggle {
                    out(&mut self.state.program_state.layered[index], now_ms);
                }
                return;
            }
        }
        let Some(theme_in) = self.template(&cue.theme_id).map(|t| t.duration_in as f64 * SECOND) else { return };
        let effects = cue.timing.effects.clone().filter(|e| !e.is_empty());
        let duration_in = effects.as_ref().and_then(|e| e.enter.as_ref()).map(|e| e.ms as f64).unwrap_or(theme_in);
        self.unclear_graphics(ports);
        let out_at_ms = cue.auto_out_ms.map(|ms| now_ms + duration_in.round() as i64 + ms as i64);
        let previous = std::mem::replace(
            &mut self.state.program_state.motion,
            MotionState {
                theme_id: Some(cue.theme_id),
                cue_id: Some(cue.id),
                item_id: Some(item_id.to_string()),
                region: Region::In,
                region_started_ms: now_ms,
                out_at_ms,
                fields: cue.fields,
                effects,
            },
        );
        let mut layered = std::mem::take(&mut self.state.program_state.layered);
        layered.push(previous);
        layered.retain(|m| m.on_air(now_ms, self.out_ms(m)));
        self.state.program_state.layered = layered;
    }

    pub(super) fn fire_auto_cues(&mut self, ports: &mut Ports) {
        let program = &self.state.program_state;
        let (Some(item_id), Some(step)) = (program.active_item_id.clone(), program.active_step_index) else { return };
        let Some(song) = self.state.service.as_ref().and_then(|s| s.item(&item_id)).and_then(|i| i.song.as_ref()) else { return };
        let due: Vec<String> = song.cues.iter().filter(|c| c.cue.timing.auto && c.steps.contains(&step)).map(|c| c.cue.id.clone()).collect();
        for cue_id in due {
            self.fire_emphasis(&item_id, &cue_id, false, ports);
        }
    }

    pub(super) fn hide_emphasis(&mut self, now_ms: i64) {
        let program = &mut self.state.program_state;
        out(&mut program.motion, now_ms);
        program.layered.iter_mut().for_each(|m| out(m, now_ms));
    }

    pub(super) fn forget_theme(&mut self, theme_id: &str) {
        let program = &mut self.state.program_state;
        if program.motion.theme_id.as_deref() == Some(theme_id) {
            program.motion = MotionState::default();
        }
        program.layered.retain(|m| m.theme_id.as_deref() != Some(theme_id));
    }
}

fn out(motion: &mut MotionState, now_ms: i64) {
    if !motion.showing(now_ms) {
        return;
    }
    motion.region = Region::Out;
    motion.region_started_ms = now_ms;
    motion.out_at_ms = None;
}
