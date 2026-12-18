use protocol::InputAction;

use crate::captions::{clean, parse_glossary, Board};
use crate::commands::{recognise, Spoken};
use crate::follow::Follower;
use crate::settings::{CaptionMode, SpeechSettings};
use crate::verses::Heard;
use crate::watch::VerseWatch;

const LINE_WIDTH: usize = 44;
const HOLD_MS: i64 = 6_000;

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Captions(String),
    Suggest(Heard),
    Do(InputAction),
    Step(usize),
    Translate(String),
}

#[derive(Debug, Clone, Default)]
pub struct Scene {
    pub key: String,
    pub steps: Vec<String>,
    pub verses: Vec<Option<u16>>,
    pub step: usize,
}

pub struct Hearing {
    switches: SpeechSettings,
    glossary: Vec<(String, String)>,
    translating: bool,
    said: Board,
    translated: Board,
    watch: VerseWatch,
    follower: Follower,
    scene_key: String,
    scene_step: Option<usize>,
    shown: String,
}

impl Hearing {
    pub fn new(settings: &SpeechSettings, translating: bool) -> Self {
        let rows = Self::rows(settings);
        Self {
            switches: settings.clone(),
            glossary: parse_glossary(&settings.vocabulary_glossary()),
            translating: translating && settings.caption_mode != CaptionMode::Original,
            said: Board::new(LINE_WIDTH, rows, HOLD_MS),
            translated: Board::new(LINE_WIDTH, rows, HOLD_MS),
            watch: VerseWatch::default(),
            follower: Follower::default(),
            scene_key: String::new(),
            scene_step: None,
            shown: String::new(),
        }
    }

    fn rows(settings: &SpeechSettings) -> usize {
        match settings.caption_mode {
            CaptionMode::Both => 1,
            _ => settings.caption_rows as usize,
        }
    }

    fn compose(&self, now_ms: i64) -> String {
        let original = self.said.show(now_ms);
        let translation = self.translated.show(now_ms);
        match self.switches.caption_mode {
            CaptionMode::Original => original,
            CaptionMode::Translated if self.translating => translation,
            CaptionMode::Translated => original,
            CaptionMode::Both if self.translating => [original, translation].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n"),
            CaptionMode::Both => original,
        }
    }

    fn publish(&mut self, now_ms: i64) -> Option<Effect> {
        let text = self.compose(now_ms);
        (text != self.shown).then(|| {
            self.shown = text.clone();
            Effect::Captions(text)
        })
    }

    fn sync(&mut self, scene: &Scene) {
        if scene.key != self.scene_key {
            self.scene_key = scene.key.clone();
            self.follower.set(&scene.steps, scene.step);
            self.scene_step = Some(scene.step);
        } else if self.scene_step != Some(scene.step) {
            self.follower.moved_to(scene.step);
            self.scene_step = Some(scene.step);
        }
    }

    pub fn hear(&mut self, text: &str, now_ms: i64, scene: &Scene) -> Vec<Effect> {
        let mut effects = Vec::new();
        let text = text.trim();
        if text.is_empty() {
            return effects;
        }
        self.sync(scene);
        if self.switches.commands {
            match recognise(text, &self.switches.wake_word) {
                Some(Spoken::Action(action)) => return vec![Effect::Do(action)],
                Some(Spoken::Verse(number)) => {
                    return scene.verses.iter().position(|v| *v == Some(number)).map(|i| vec![Effect::Step(i)]).unwrap_or_default();
                }
                None => {}
            }
        }
        if self.switches.captions {
            if let Some(line) = clean(text, &self.glossary) {
                self.said.push(&line, now_ms);
                if self.translating {
                    effects.push(Effect::Translate(line));
                }
                let wait = self.translating && self.switches.caption_mode == CaptionMode::Translated;
                if !wait {
                    effects.extend(self.publish(now_ms));
                }
            }
        }
        if self.switches.verses {
            effects.extend(self.watch.hear(text, now_ms).into_iter().map(Effect::Suggest));
        }
        if self.switches.follow && !scene.steps.is_empty() {
            if let Some(go) = self.follower.hear(text, now_ms) {
                self.scene_step = Some(go.index);
                effects.push(Effect::Step(go.index));
            }
        }
        effects
    }

    pub fn translated(&mut self, line: Option<String>, now_ms: i64) -> Option<Effect> {
        if let Some(line) = line {
            self.translated.push(&line, now_ms);
        } else if self.switches.caption_mode == CaptionMode::Translated {
            self.translated.push(&self.said.show(now_ms), now_ms);
        }
        self.publish(now_ms)
    }

    pub fn tick(&mut self, now_ms: i64) -> Option<Effect> {
        self.publish(now_ms)
    }

    pub fn reset(&mut self) -> Option<Effect> {
        self.said.clear();
        self.translated.clear();
        self.watch.forget();
        self.follower.clear();
        self.scene_key.clear();
        self.scene_step = None;
        (!self.shown.is_empty()).then(|| {
            self.shown.clear();
            Effect::Captions(String::new())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(change: impl FnOnce(&mut SpeechSettings)) -> SpeechSettings {
        let mut s = SpeechSettings { verses: false, captions: false, ..SpeechSettings::default() };
        change(&mut s);
        s
    }

    fn song() -> Scene {
        Scene {
            key: "a".into(),
            steps: vec!["Amazing grace how sweet the sound".into(), "That saved a wretch like me".into(), "I once was lost but now am found".into()],
            verses: vec![None; 3],
            step: 0,
        }
    }

    #[test]
    fn captions_appear_and_fade() {
        let mut h = Hearing::new(&settings(|s| s.captions = true), false);
        assert_eq!(h.hear("Welcome [BLANK_AUDIO] everyone", 0, &Scene::default()), vec![Effect::Captions("Welcome everyone".into())]);
        assert_eq!(h.tick(3_000), None);
        assert_eq!(h.tick(7_000), Some(Effect::Captions(String::new())));
        assert_eq!(h.tick(8_000), None);
    }

    #[test]
    fn a_translated_caption_waits_for_its_translation_and_falls_back_to_the_original() {
        let mut h = Hearing::new(&settings(|s| { s.captions = true; s.caption_mode = CaptionMode::Translated; }), true);
        assert_eq!(h.hear("Good morning", 0, &Scene::default()), vec![Effect::Translate("Good morning".into())]);
        assert_eq!(h.translated(Some("Magandang umaga".into()), 500), Some(Effect::Captions("Magandang umaga".into())));
        let mut h = Hearing::new(&settings(|s| { s.captions = true; s.caption_mode = CaptionMode::Translated; }), true);
        h.hear("Good morning", 0, &Scene::default());
        assert_eq!(h.translated(None, 4_000), Some(Effect::Captions("Good morning".into())));
    }

    #[test]
    fn both_languages_show_one_line_each() {
        let mut h = Hearing::new(&settings(|s| { s.captions = true; s.caption_mode = CaptionMode::Both; }), true);
        let first = h.hear("Good morning", 0, &Scene::default());
        assert_eq!(first, vec![Effect::Translate("Good morning".into()), Effect::Captions("Good morning".into())]);
        assert_eq!(h.translated(Some("Buenos días".into()), 700), Some(Effect::Captions("Good morning\nBuenos días".into())));
    }

    #[test]
    fn without_a_translator_the_original_is_shown() {
        let mut h = Hearing::new(&settings(|s| { s.captions = true; s.caption_mode = CaptionMode::Both; }), false);
        assert_eq!(h.hear("Good morning", 0, &Scene::default()), vec![Effect::Captions("Good morning".into())]);
    }

    #[test]
    fn spoken_references_become_suggestions_and_never_captions_when_captions_are_off() {
        let mut h = Hearing::new(&settings(|s| s.verses = true), false);
        let effects = h.hear("turn to John chapter 3 verse 16", 0, &Scene::default());
        assert!(matches!(effects.as_slice(), [Effect::Suggest(heard)] if heard.reference == "John 3:16"));
    }

    #[test]
    fn commands_act_and_are_not_captioned() {
        let mut h = Hearing::new(&settings(|s| { s.commands = true; s.captions = true; }), false);
        assert_eq!(h.hear("next slide", 0, &Scene::default()), vec![Effect::Do(InputAction::Next)]);
        assert_eq!(h.hear("palto black screen", 100, &Scene::default()), vec![Effect::Do(InputAction::Black)]);
        let scene = Scene { verses: vec![Some(1), Some(2), Some(3)], ..song() };
        assert_eq!(h.hear("go to verse two", 200, &scene), vec![Effect::Step(1)]);
        assert!(h.hear("go to verse nine", 300, &scene).is_empty());
    }

    #[test]
    fn commands_are_ignored_while_the_switch_is_off() {
        let mut h = Hearing::new(&settings(|s| s.captions = true), false);
        assert_eq!(h.hear("next slide", 0, &Scene::default()), vec![Effect::Captions("next slide".into())]);
    }

    #[test]
    fn singing_moves_the_slides_only_when_following_is_on() {
        let mut off = Hearing::new(&settings(|_| {}), false);
        assert!(off.hear("I once was lost but now am found", 0, &song()).is_empty());
        let mut on = Hearing::new(&settings(|s| s.follow = true), false);
        assert_eq!(on.hear("I once was lost but now am found", 0, &song()), vec![Effect::Step(2)]);
    }

    #[test]
    fn the_operator_moving_the_slide_is_respected() {
        let mut h = Hearing::new(&settings(|s| s.follow = true), false);
        h.hear("amazing grace how sweet", 0, &song());
        let moved = Scene { step: 2, ..song() };
        assert!(h.hear("I once was lost", 1_000, &moved).is_empty(), "already on that slide");
    }

    #[test]
    fn resetting_clears_the_screen_once() {
        let mut h = Hearing::new(&settings(|s| s.captions = true), false);
        h.hear("hello", 0, &Scene::default());
        assert_eq!(h.reset(), Some(Effect::Captions(String::new())));
        assert_eq!(h.reset(), None);
    }
}
