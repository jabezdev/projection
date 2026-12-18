use protocol::{DisplayMode, EngineEvent, EngineSnapshot, LiveService, ProgramState};
use serde::Serialize;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Shown {
    pub service: String,
    pub title: String,
    pub text: String,
    pub parallel: String,
    pub hidden: bool,
}

#[derive(Default)]
pub struct Live {
    service: Option<LiveService>,
    program: ProgramState,
    last: Shown,
}

impl Live {
    pub fn of(snapshot: &EngineSnapshot) -> Self {
        let mut live = Self { service: snapshot.service.clone(), program: snapshot.program_state.clone(), last: Shown::default() };
        live.last = live.view();
        live
    }

    fn view(&self) -> Shown {
        let program = &self.program;
        let title = self
            .service
            .as_ref()
            .zip(program.active_item_id.as_deref())
            .and_then(|(service, id)| service.item(id))
            .map(|item| item.title.clone().or_else(|| item.song.as_ref().map(|song| song.title.clone())).unwrap_or_default())
            .unwrap_or_default();
        Shown {
            service: self.service.as_ref().map(|s| s.service.title.clone()).unwrap_or_default(),
            title,
            text: program.active_text.clone(),
            parallel: program.active_parallel.clone(),
            hidden: program.display != DisplayMode::Live || program.cleared.slide,
        }
    }

    pub fn apply(&mut self, event: &EngineEvent) -> bool {
        match event {
            EngineEvent::ServiceChanged { service, .. } => self.service = service.clone(),
            EngineEvent::ProgramChanged { program_state, .. } => self.program = program_state.clone(),
            _ => return false,
        }
        if !self.program.frozen {
            self.last = self.view();
        }
        true
    }

    pub fn shown(&self) -> &Shown {
        &self.last
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program(text: &str) -> EngineEvent {
        EngineEvent::ProgramChanged { program_state: ProgramState { active_text: text.into(), ..ProgramState::default() }, version: 1 }
    }

    #[test]
    fn the_phone_follows_the_text_on_the_screen() {
        let mut live = Live::default();
        assert!(live.apply(&program("Amazing grace")));
        assert_eq!(live.shown().text, "Amazing grace");
        assert!(!live.shown().hidden);
    }

    #[test]
    fn black_logo_and_cleared_text_hide_the_words() {
        let mut live = Live::default();
        let mut state = ProgramState { active_text: "Amazing grace".into(), display: DisplayMode::Black, ..ProgramState::default() };
        live.apply(&EngineEvent::ProgramChanged { program_state: state.clone(), version: 1 });
        assert!(live.shown().hidden);
        state.display = DisplayMode::Live;
        state.cleared.slide = true;
        live.apply(&EngineEvent::ProgramChanged { program_state: state, version: 2 });
        assert!(live.shown().hidden);
    }

    #[test]
    fn a_frozen_screen_keeps_the_last_words() {
        let mut live = Live::default();
        live.apply(&program("First"));
        let frozen = ProgramState { active_text: "Second".into(), frozen: true, ..ProgramState::default() };
        live.apply(&EngineEvent::ProgramChanged { program_state: frozen, version: 2 });
        assert_eq!(live.shown().text, "First");
        live.apply(&program("Third"));
        assert_eq!(live.shown().text, "Third");
    }

    #[test]
    fn other_events_change_nothing() {
        let mut live = Live::default();
        assert!(!live.apply(&EngineEvent::Error { source: "x".into(), message: "y".into(), recoverable: true }));
    }
}
