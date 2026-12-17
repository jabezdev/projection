use super::*;

impl Engine {
    pub(super) fn mark_shown(&mut self) {
        let program = &mut self.state.program_state;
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
