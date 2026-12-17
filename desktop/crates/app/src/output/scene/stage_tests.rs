use protocol::model::{Element, ItemContent, Layout, LayoutKind, Service, ServiceItem, Theme, TimerTone};
use protocol::{LiveService, OutputConfig, ProgramState, SessionItem, SessionItemKind, StageState, StageTimer, TimerKind};

use super::*;

fn stage(elements: Vec<Element>) -> Theme {
    Theme::from_layout("stage1", "Stage", Layout { kind: LayoutKind::Stage, elements, ..Layout::default() })
}

fn config() -> OutputConfig {
    OutputConfig { stage_layout: "stage1".into(), ..OutputConfig::default() }
}

fn paused(kind: TimerKind, remaining_ms: i64) -> ProgramState {
    ProgramState { stage: StageState { message: String::new(), timer: Some(StageTimer { duration_ms: 0, remaining_ms, running_since_ms: None, kind }) }, ..ProgramState::default() }
}

fn deck() -> LiveService {
    let item = SessionItem { id: "p".into(), title: Some("Sermon".into()), kind: SessionItemKind::Presentation { path: "/p/1.png".into(), slides: vec!["/p/1.png".into(), "/p/2.png".into()], sections: vec![] }, song: None, background: None, layout: None };
    let saved = ServiceItem { id: "p".into(), title: Some("Sermon".into()), notes: Some("Whole talk".into()), background: None, content: ItemContent::Presentation { media_id: None, slides: vec![], sections: vec![], notes: vec!["Say hello".into(), String::new()] } };
    LiveService { service: Service { id: "1".into(), scheduled_at_ms: 0, title: "Sunday".into(), leader: None, notes: None, ended_at_ms: None, items: vec![saved] }, items: vec![item] }
}

#[test]
fn timer_tokens_show_the_time_and_what_state_it_is_in() {
    let themes = [stage(vec![Element::text("t", "Timer", (0, 0, 500, 500), "{timer}"), Element::text("l", "Label", (0, 500, 500, 500), "{timer.label}")])];
    let config = config();
    let program = paused(TimerKind::Down, 90_000);
    let input = stage_input(&Context { config: &config, program: &program, service: None, themes: &themes }).expect("a stage layout");
    assert_eq!((input.fields["e.t"].as_str(), input.fields["e.l"].as_str()), ("1:30", "Wrap up"));
    let up = paused(TimerKind::Up, 65_000);
    let input = stage_input(&Context { config: &config, program: &up, service: None, themes: &themes }).expect("a stage layout");
    assert_eq!((input.fields["e.t"].as_str(), input.fields["e.l"].as_str()), ("1:05", "Paused"));
    let none = ProgramState::default();
    let input = stage_input(&Context { config: &config, program: &none, service: None, themes: &themes }).expect("a stage layout");
    assert_eq!(input.fields["e.t"], "");
}

#[test]
fn timer_text_turns_amber_then_red_and_other_text_stays() {
    let layout = Layout { elements: vec![Element::text("t", "Timer", (0, 0, 500, 500), "Left {timer}"), Element::text("c", "Clock", (0, 500, 500, 500), "{time}")], ..Layout::default() };
    let color = |tone, id: &str| tinted(&layout, tone).element(id).and_then(|e| e.style.get("color").cloned());
    assert_eq!(color(Some(TimerTone::Warn), "t").as_deref(), Some("#ff8a1f"));
    assert_eq!(color(Some(TimerTone::Over), "t").as_deref(), Some("#d7263d"));
    assert_eq!(color(Some(TimerTone::Calm), "t"), None);
    assert_eq!(color(Some(TimerTone::Over), "c"), None);
}

#[test]
fn the_stage_redraws_every_second_only_when_a_token_needs_it() {
    let secs = std::time::Duration::from_secs;
    let refresh = |elements: Vec<Element>, program: &ProgramState| stage_refresh(&Context { config: &config(), program, service: None, themes: &[stage(elements)] });
    let idle = ProgramState::default();
    let running = ProgramState { stage: StageState { message: String::new(), timer: Some(StageTimer { duration_ms: 0, remaining_ms: 5_000, running_since_ms: Some(0), kind: TimerKind::Down }) }, ..ProgramState::default() };
    assert_eq!(refresh(vec![Element::text("c", "Clock", (0, 0, 9, 9), "{time}")], &running), Some(secs(15)));
    assert_eq!(refresh(vec![Element::text("c", "Clock", (0, 0, 9, 9), "{time.seconds}")], &idle), Some(secs(1)));
    assert_eq!(refresh(vec![Element::text("t", "Timer", (0, 0, 9, 9), "{timer}")], &idle), Some(secs(15)));
    assert_eq!(refresh(vec![Element::text("t", "Timer", (0, 0, 9, 9), "{timer}")], &running), Some(secs(1)));
    assert_eq!(stage_refresh(&Context { config: &OutputConfig::default(), program: &idle, service: None, themes: &[] }), None);
}

#[test]
fn a_speaker_layout_shows_the_slide_images_and_notes() {
    let image = |id: &str, path: &str| Element::new(id, id, (0, 0, 400, 400), protocol::model::ElementContent::Image { path: path.into(), fit: Default::default() });
    let themes = [stage(vec![image("now", "{slide.image}"), image("next", "{next.image}"), Element::text("n", "Notes", (0, 500, 900, 400), "{notes}")])];
    let live = deck();
    let config = config();
    let paths = |program: &ProgramState| {
        let input = stage_input(&Context { config: &config, program, service: Some(&live), themes: &themes }).expect("a stage layout");
        let src = |id: &str| input.template.layers.iter().find(|l| l.id == id).and_then(|l| match &l.kind { motion::LayerKind::Image { src, .. } => Some(src.clone()), _ => None });
        (src("now"), src("next"), input.fields["e.n"].clone())
    };
    let first = ProgramState { active_item_id: Some("p".into()), active_step_index: Some(0), ..ProgramState::default() };
    assert_eq!(paths(&first), (Some("/p/1.png".into()), Some("/p/2.png".into()), "Say hello".into()));
    let last = ProgramState { active_step_index: Some(1), ..first };
    assert_eq!(paths(&last), (Some("/p/2.png".into()), None, "Whole talk".into()));
}
