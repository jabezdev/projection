use protocol::{Action, DisplayMode, ProgramState};

#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    Do(Action),
    Text(String),
}

type Layer = (bool, bool, fn(Option<bool>) -> Action);

fn set(on: bool) -> Option<bool> {
    Some(on)
}

pub fn plan(before: &ProgramState, now: &ProgramState) -> Vec<Step> {
    let mut steps = Vec::new();
    let moved = now.active_item_id != before.active_item_id || now.active_step_index != before.active_step_index;
    match &now.active_item_id {
        Some(item_id) if moved => steps.push(Step::Do(Action::Cue { item_id: item_id.clone(), index: now.active_step_index.unwrap_or(0) })),
        None if (moved || now.active_text != before.active_text) && !now.active_text.is_empty() => steps.push(Step::Text(now.active_text.clone())),
        _ => {}
    }
    if now.display != before.display {
        steps.push(Step::Do(Action::Black { on: set(now.display == DisplayMode::Black) }));
        steps.push(Step::Do(Action::Logo { on: set(now.display == DisplayMode::Logo) }));
    }
    let (was, is) = (before.cleared, now.cleared);
    let layers: [Layer; 7] = [
        (was.slide, is.slide, |on| Action::ClearSlide { on }),
        (was.background, is.background, |on| Action::ClearBackground { on }),
        (was.audio, is.audio, |on| Action::ClearAudio { on }),
        (was.messages, is.messages, |on| Action::ClearMessages { on }),
        (was.graphics, is.graphics, |on| Action::ClearGraphics { on }),
        (was.lower_third, is.lower_third, |on| Action::ClearLowerThird { on }),
        (was.overlays, is.overlays, |on| Action::ClearOverlays { on }),
    ];
    for (was, is, make) in layers {
        if was != is {
            steps.push(Step::Do(make(set(is))));
        }
    }
    if now.frozen != before.frozen {
        steps.push(Step::Do(Action::Freeze { on: set(now.frozen) }));
    }
    if now.stage.message != before.stage.message {
        steps.push(Step::Do(if now.stage.message.is_empty() { Action::ClearStageMessage } else { Action::StageMessage { text: now.stage.message.clone() } }));
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(item: &str, step: u32) -> ProgramState {
        ProgramState { active_item_id: Some(item.into()), active_step_index: Some(step), ..ProgramState::default() }
    }

    #[test]
    fn nothing_changed_means_nothing_to_do() {
        assert!(plan(&at("a", 1), &at("a", 1)).is_empty());
        assert!(plan(&ProgramState::default(), &ProgramState::default()).is_empty());
    }

    #[test]
    fn a_new_slide_is_cued_by_item_and_number() {
        assert_eq!(plan(&at("a", 1), &at("a", 2)), vec![Step::Do(Action::Cue { item_id: "a".into(), index: 2 })]);
        assert_eq!(plan(&ProgramState::default(), &at("b", 0)), vec![Step::Do(Action::Cue { item_id: "b".into(), index: 0 })]);
    }

    #[test]
    fn free_text_follows_when_there_is_no_item() {
        let text = ProgramState { active_text: "Welcome".into(), ..ProgramState::default() };
        assert_eq!(plan(&at("a", 0), &text), vec![Step::Text("Welcome".into())]);
        assert!(plan(&text, &text).is_empty());
    }

    #[test]
    fn screen_states_are_set_not_switched() {
        let mut now = at("a", 1);
        now.display = DisplayMode::Black;
        now.frozen = true;
        now.cleared.graphics = true;
        now.stage.message = "Wrap up".into();
        let steps = plan(&at("a", 1), &now);
        assert!(steps.contains(&Step::Do(Action::Black { on: Some(true) })));
        assert!(steps.contains(&Step::Do(Action::Logo { on: Some(false) })));
        assert!(steps.contains(&Step::Do(Action::Freeze { on: Some(true) })));
        assert!(steps.contains(&Step::Do(Action::ClearGraphics { on: Some(true) })));
        assert!(steps.contains(&Step::Do(Action::StageMessage { text: "Wrap up".into() })));
        let back = plan(&now, &at("a", 1));
        assert!(back.contains(&Step::Do(Action::Black { on: Some(false) })));
        assert!(back.contains(&Step::Do(Action::ClearStageMessage)));
    }
}
