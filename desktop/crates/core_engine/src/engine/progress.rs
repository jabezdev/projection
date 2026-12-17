use super::*;

impl Engine {
    pub(super) fn mark_shown(&mut self, now_ms: i64) {
        let program = &mut self.state.program_state;
        program.active_since_ms = program.active_item_id.as_ref().map(|_| now_ms);
        if let Some(id) = &program.active_item_id {
            if !program.shown_item_ids.contains(id) {
                program.shown_item_ids.push(id.clone());
            }
        }
    }

    pub(super) fn reset_progress(&mut self) {
        self.state.program_state.shown_item_ids.clear();
    }
}
