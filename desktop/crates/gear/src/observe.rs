use protocol::EngineSnapshot;

use crate::look::Look;
use crate::presenters::PresenterCommand;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observed {
    pub look: Look,
    pub text: String,
    pub item: Option<usize>,
    pub step: Option<u32>,
    pub hidden: bool,
}

impl Observed {
    pub fn of(snapshot: &EngineSnapshot) -> Self {
        let program = &snapshot.program_state;
        let look = Look::of(snapshot);
        let hidden = matches!(look, Look::Black | Look::Logo | Look::Empty);
        let item = snapshot.service.as_ref().zip(program.active_item_id.as_ref()).and_then(|(live, id)| live.service.items.iter().position(|item| &item.id == id));
        Self { look, text: if hidden { String::new() } else { program.active_text.clone() }, item, step: program.active_step_index, hidden }
    }
}

pub fn presenter_step(before: &Observed, now: &Observed) -> Option<PresenterCommand> {
    if now.hidden {
        return (!before.hidden).then_some(PresenterCommand::Clear);
    }
    if before.hidden || before.item.is_none() || now.item.is_none() {
        return None;
    }
    if before.item == now.item {
        return match (before.step, now.step) {
            (Some(was), Some(is)) if is == was + 1 => Some(PresenterCommand::Next),
            (Some(was), Some(is)) if is + 1 == was => Some(PresenterCommand::Previous),
            _ => None,
        };
    }
    match (before.item, now.item) {
        (Some(was), Some(is)) if is == was + 1 => Some(PresenterCommand::Next),
        (Some(was), Some(is)) if is + 1 == was => Some(PresenterCommand::Previous),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(item: usize, step: u32) -> Observed {
        Observed { look: Look::Song, text: "words".into(), item: Some(item), step: Some(step), hidden: false }
    }

    fn hidden() -> Observed {
        Observed { look: Look::Black, text: String::new(), item: Some(1), step: Some(0), hidden: true }
    }

    #[test]
    fn steps_inside_a_song_follow_the_direction() {
        assert_eq!(presenter_step(&shown(1, 0), &shown(1, 1)), Some(PresenterCommand::Next));
        assert_eq!(presenter_step(&shown(1, 3), &shown(1, 2)), Some(PresenterCommand::Previous));
        assert_eq!(presenter_step(&shown(1, 0), &shown(1, 4)), None, "a jump is not a step");
        assert_eq!(presenter_step(&shown(1, 2), &shown(1, 2)), None);
    }

    #[test]
    fn moving_to_the_next_or_previous_item_is_one_step() {
        assert_eq!(presenter_step(&shown(1, 5), &shown(2, 0)), Some(PresenterCommand::Next));
        assert_eq!(presenter_step(&shown(2, 0), &shown(1, 5)), Some(PresenterCommand::Previous));
        assert_eq!(presenter_step(&shown(1, 0), &shown(4, 0)), None);
    }

    #[test]
    fn going_dark_clears_once_and_coming_back_does_nothing() {
        assert_eq!(presenter_step(&shown(1, 0), &hidden()), Some(PresenterCommand::Clear));
        assert_eq!(presenter_step(&hidden(), &hidden()), None);
        assert_eq!(presenter_step(&hidden(), &shown(1, 0)), None);
    }
}
