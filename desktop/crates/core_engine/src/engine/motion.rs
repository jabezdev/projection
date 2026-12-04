use ::motion::{MotionTemplate, Region};
use protocol::MotionState;

use super::*;

impl Engine {
    fn template(&self, theme_id: &str) -> Option<&MotionTemplate> {
        self.state.themes.iter().find(|t| t.id == theme_id)?.motion.as_ref()
    }

    pub(super) fn show_emphasis(&mut self, item_id: &str, cue_id: &str, ports: &mut Ports) {
        let now_ms = ports.now_ms;
        let Some(cue) = self.state.service.as_ref().and_then(|s| s.cue(item_id, cue_id)).cloned() else { return };
        let program = &self.state.program_state;
        let same = program.motion.cue_id.as_deref() == Some(cue_id) && program.motion.item_id.as_deref() == Some(item_id);
        if same && !program.cleared.graphics && program.motion.showing(now_ms) {
            self.hide_emphasis(now_ms);
            return;
        }
        let Some(duration_in) = self.template(&cue.theme_id).map(|t| t.duration_in) else { return };
        self.unclear_graphics(ports);
        let out_at_ms = cue.auto_out_ms.map(|ms| now_ms + (duration_in * 1000.0).round() as i64 + ms as i64);
        self.state.program_state.motion = MotionState {
            theme_id: Some(cue.theme_id),
            cue_id: Some(cue.id),
            item_id: Some(item_id.to_string()),
            region: Region::In,
            region_started_ms: now_ms,
            out_at_ms,
            fields: cue.fields,
        };
    }

    pub(super) fn hide_emphasis(&mut self, now_ms: i64) {
        let motion = &mut self.state.program_state.motion;
        if !motion.showing(now_ms) {
            return;
        }
        motion.region = Region::Out;
        motion.region_started_ms = now_ms;
        motion.out_at_ms = None;
    }

    pub(super) fn forget_theme(&mut self, theme_id: &str) {
        if self.state.program_state.motion.theme_id.as_deref() == Some(theme_id) {
            self.state.program_state.motion = MotionState::default();
        }
    }
}
