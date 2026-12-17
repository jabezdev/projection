use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use protocol::model::split_slides;
use protocol::model::{ItemContent, SongLook};
use protocol::{LiveService, OutputConfig, SessionItemKind};

use crate::output::scene::lyric_style;
use render_engine::{split_to_fit, Fonts, LyricStyle, SlideText};

const MEASURE_SIZE: (u32, u32) = (1920, 1080);
const CACHE_LIMIT: usize = 4000;

type Styles = HashMap<Option<String>, LyricStyle>;

type Splits = HashMap<(Option<String>, SlideText), Vec<SlideText>>;

#[derive(Default)]
pub struct Fitter {
    fonts: OnceLock<Arc<Fonts>>,
    state: Mutex<(Styles, Splits)>,
    config: Mutex<OutputConfig>,
}

impl Fitter {
    pub fn set_fonts(&self, fonts: Arc<Fonts>) {
        let _ = self.fonts.set(fonts);
    }

    pub fn set_config(&self, config: &OutputConfig) -> bool {
        let bible = config.bible_looks.iter().map(|l| (Some(l.id.clone()), config.with_bible_look(Some(&l.id))));
        let songs = config.looks.iter().map(|l| (Some(format!("look:{}", l.id)), config.for_song(Some(&SongLook { id: Some(l.id.clone()), changes: Default::default() }))));
        let styles: Styles = std::iter::once((None, config.for_song(None))).chain(bible).chain(songs).map(|(key, c)| (key, lyric_style(&c))).collect();
        *self.config.lock().expect("fitter poisoned") = config.clone();
        let mut state = self.state.lock().expect("fitter poisoned");
        let same = state.0.len() == styles.len() && styles.iter().all(|(k, s)| state.0.get(k).is_some_and(|old| fit_fields(old) == fit_fields(s)));
        if same {
            return false;
        }
        *state = (styles, HashMap::new());
        true
    }

    fn split(&self, look: Option<&str>, slide: SlideText) -> Vec<SlideText> {
        self.split_with(look.map(str::to_string), None, slide)
    }

    fn split_with(&self, look: Option<String>, song: Option<&SongLook>, slide: SlideText) -> Vec<SlideText> {
        let Some(fonts) = self.fonts.get() else { return vec![slide] };
        let mut state = self.state.lock().expect("fitter poisoned");
        if let (Some(key), Some(song)) = (look.as_ref(), song) {
            state.0.entry(Some(key.clone())).or_insert_with(|| lyric_style(&self.config.lock().expect("fitter poisoned").for_song(Some(song))));
        }
        let look = look.filter(|l| state.0.contains_key(&Some(l.clone())));
        let Some(style) = state.0.get(&look).cloned() else { return vec![slide] };
        let key = (look, slide);
        if let Some(found) = state.1.get(&key) {
            return found.clone();
        }
        let parts = split_to_fit(fonts, &style, MEASURE_SIZE, &key.1);
        if state.1.len() > CACHE_LIMIT {
            state.1.clear();
        }
        state.1.insert(key, parts.clone());
        parts
    }

    pub fn apply(&self, live: &mut LiveService) {
        if self.fonts.get().is_none() {
            return;
        }
        let looks: HashMap<String, String> = live
            .service
            .items
            .iter()
            .filter_map(|i| match &i.content {
                ItemContent::Scripture { look: Some(look), .. } => Some((i.id.clone(), look.clone())),
                _ => None,
            })
            .collect();
        for item in &mut live.items {
            let look = looks.get(&item.id).map(String::as_str);
            let SessionItemKind::Text { steps, parallel, captions } = &mut item.kind else { continue };
            if let Some(song) = item.song.as_mut() {
                let look = song.look.clone();
                let key = song_key(look.as_ref());
                for section in &mut song.sections {
                    let slides: Vec<String> = split_slides(&section.lyrics)
                        .into_iter()
                        .flat_map(|text| self.split_with(key.clone(), look.as_ref(), SlideText { text, ..Default::default() }))
                        .map(|s| s.text)
                        .collect();
                    section.lyrics = slides.join("\n\n");
                }
                *steps = song.sections.iter().flat_map(|s| split_slides(&s.lyrics)).collect();
                continue;
            }
            let at = |list: &[String], i: usize| list.get(i).cloned().unwrap_or_default();
            let mut fitted = (Vec::new(), Vec::new(), Vec::new());
            for (i, text) in steps.iter().enumerate() {
                for part in self.split(look, SlideText { text: text.clone(), parallel: at(parallel, i), caption: at(captions, i), credit: String::new() }) {
                    fitted.0.push(part.text);
                    fitted.1.push(part.parallel);
                    fitted.2.push(part.caption);
                }
            }
            let had_parallel = !parallel.is_empty();
            let had_captions = !captions.is_empty();
            *steps = fitted.0;
            *parallel = if had_parallel { fitted.1 } else { Vec::new() };
            *captions = if had_captions { fitted.2 } else { Vec::new() };
        }
    }
}

fn song_key(look: Option<&SongLook>) -> Option<String> {
    match look {
        Some(l) if !l.changes.is_empty() => Some(format!("song:{}", serde_json::to_string(l).unwrap_or_default())),
        Some(SongLook { id: Some(id), .. }) => Some(format!("look:{id}")),
        _ => None,
    }
}

fn fit_fields(style: &LyricStyle) -> (String, u32, u16, bool, bool, u32, u32, u32, u32, u32) {
    (
        style.font.clone(),
        style.size.to_bits(),
        style.weight,
        style.italic,
        style.caps,
        style.margin_x.to_bits(),
        style.margin_y.to_bits(),
        style.line_height.to_bits(),
        style.letter_spacing.to_bits(),
        style.border.to_bits(),
    )
}
