use protocol::model::{Author, Credits};
use protocol::{OutputConfig, ProgramState, SessionItem, SessionItemKind};

pub fn credit_line(config: &OutputConfig, program: &ProgramState, item: Option<&SessionItem>) -> String {
    let Some(item) = item else { return String::new() };
    let (Some(song), SessionItemKind::Text { steps, .. }, Some(step)) = (&item.song, &item.kind, program.active_step_index) else { return String::new() };
    let on_air = steps.get(step as usize).is_some_and(|text| *text == program.active_text);
    if !on_air || !config.credit.shows(step, steps.len()) {
        return String::new();
    }
    config.credit.line(&song.title, &song.credits)
}

pub fn sample_credit(config: &OutputConfig) -> String {
    let credits = Credits {
        authors: vec![Author { name: "John Newton".into(), role: None }],
        copyright: Some("Public Domain".into()),
        ccli: Some("22025".into()),
        ..Credits::default()
    };
    match config.credit.show {
        protocol::CreditShow::Off => String::new(),
        _ => config.credit.line("Amazing Grace", &credits),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::model::{Section, SectionKind};
    use protocol::{CreditConfig, CreditShow, LiveSong};

    fn song(steps: &[&str]) -> SessionItem {
        let credits = Credits { copyright: Some("Public Domain".into()), ccli: Some("22025".into()), ..Credits::default() };
        let section = Section { id: "v".into(), kind: SectionKind::Verse, number: Some(1), name: None, color: None, lyrics: "one".into() };
        let song = LiveSong { song_id: "s".into(), version_id: "v1".into(), sections: vec![section], title: "Song".into(), credits, cues: Vec::new(), look: None };
        SessionItem { id: "1".into(), title: None, kind: SessionItemKind::text(steps.iter().map(|s| s.to_string()).collect()), song: Some(song), background: None }
    }

    fn program(step: u32, text: &str) -> ProgramState {
        ProgramState { active_item_id: Some("1".into()), active_step_index: Some(step), active_text: text.into(), ..Default::default() }
    }

    fn with(show: CreditShow) -> OutputConfig {
        OutputConfig { credit: CreditConfig { show, ..CreditConfig::default() }, ..OutputConfig::default() }
    }

    #[test]
    fn the_first_slide_carries_the_line_and_later_ones_do_not() {
        let item = song(&["a", "b", "c"]);
        let config = with(CreditShow::First);
        assert_eq!(credit_line(&config, &program(0, "a"), Some(&item)), "Public Domain. CCLI Song #22025.");
        assert_eq!(credit_line(&config, &program(1, "b"), Some(&item)), "");
    }

    #[test]
    fn last_and_all_follow_the_step() {
        let item = song(&["a", "b", "c"]);
        assert_eq!(credit_line(&with(CreditShow::Last), &program(0, "a"), Some(&item)), "");
        assert!(!credit_line(&with(CreditShow::Last), &program(2, "c"), Some(&item)).is_empty());
        assert!(!credit_line(&with(CreditShow::All), &program(1, "b"), Some(&item)).is_empty());
        assert_eq!(credit_line(&with(CreditShow::Off), &program(0, "a"), Some(&item)), "");
    }

    #[test]
    fn typed_text_and_non_song_items_get_no_line() {
        let item = song(&["a", "b"]);
        assert_eq!(credit_line(&with(CreditShow::All), &program(0, "something typed"), Some(&item)), "");
        let plain = SessionItem { song: None, ..item };
        assert_eq!(credit_line(&with(CreditShow::All), &program(0, "a"), Some(&plain)), "");
        assert_eq!(credit_line(&with(CreditShow::All), &program(0, "a"), None), "");
    }

    #[test]
    fn clearing_the_words_takes_the_line_with_them() {
        let item = song(&["a"]);
        let service = protocol::LiveService { service: protocol::model::Service { id: "1".into(), scheduled_at_ms: 0, title: "S".into(), leader: None, notes: None, ended_at_ms: None, items: Vec::new() }, items: vec![item] };
        let mut live = program(0, "a");
        let shown = crate::output::scene::main_scene(&OutputConfig::default(), &live, Some(&service), None, &[]);
        assert_eq!(shown.credit, "Public Domain. CCLI Song #22025.");
        live.cleared.slide = true;
        assert_eq!(crate::output::scene::main_scene(&OutputConfig::default(), &live, Some(&service), None, &[]).credit, "");
    }
}
