use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use protocol::model::{ChordMark, ItemContent, Section, SongLook};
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
            let SessionItemKind::Text { steps, parallel, captions, line_languages } = &mut item.kind else { continue };
            if let Some(song) = item.song.as_mut() {
                let song_look = song.look.clone();
                let key = song_key(song_look.as_ref());
                let mut new_steps = Vec::new();
                let mut new_captions = Vec::new();
                let mut new_langs = Vec::new();
                let mut new_bgs = Vec::new();
                let mut step_map: Vec<u32> = Vec::with_capacity(steps.len());
                let mut old_step = 0usize;

                if song.has_title_slide && !steps.is_empty() {
                    step_map.push(0);
                    new_steps.push(steps[0].clone());
                    new_captions.push(captions.first().cloned().unwrap_or_default());
                    new_langs.push(Vec::new());
                    new_bgs.push(song.step_backgrounds.first().cloned().flatten());
                    old_step = 1;
                }

                for section in &mut song.sections {
                    let orig_slides = section.slides();
                    let orig_langs = section.slide_line_languages();
                    let orig_chords = section.effective_chords();
                    let orig_notes = std::mem::take(&mut section.slide_notes);
                    let mut out_slides = Vec::new();
                    let mut out_chords: Vec<ChordMark> = Vec::new();
                    let mut out_langs: Vec<String> = Vec::new();
                    let mut out_notes: Vec<String> = Vec::new();

                    for (slide_idx, text) in orig_slides.into_iter().enumerate() {
                        let first_new = new_steps.len() as u32;
                        step_map.push(first_new);
                        let langs = orig_langs.get(slide_idx).cloned().unwrap_or_default();
                        let bg = song.step_backgrounds.get(old_step).cloned().flatten();
                        let parts = self.split_with(key.clone(), song_look.as_ref(), SlideText { text, line_languages: langs, ..Default::default() });
                        let slide_chords: Vec<&ChordMark> = orig_chords.iter().filter(|c| c.slide as usize == slide_idx).collect();
                        let mut line_offset = 0u32;
                        for (part_idx, part) in parts.into_iter().enumerate() {
                            let new_slide_idx = out_slides.len() as u32;
                            let part_lines = part.text.lines().count() as u32;
                            for mark in &slide_chords {
                                if mark.line >= line_offset && mark.line < line_offset + part_lines {
                                    out_chords.push(ChordMark {
                                        slide: new_slide_idx,
                                        line: mark.line - line_offset,
                                        column: mark.column,
                                        chord: mark.chord.clone(),
                                    });
                                }
                            }
                            line_offset += part_lines;
                            out_slides.push(part.text.clone());
                            let part_langs = if part.line_languages.is_empty() {
                                vec![String::new(); part_lines as usize]
                            } else {
                                part.line_languages.clone()
                            };
                            out_langs.extend(part_langs);
                            out_notes.push(if part_idx == 0 { orig_notes.get(slide_idx).cloned().unwrap_or_default() } else { String::new() });
                            new_steps.push(part.text);
                            new_captions.push(String::new());
                            new_langs.push(part.line_languages);
                            new_bgs.push(bg.clone());
                        }
                        old_step += 1;
                    }
                    while out_notes.last().is_some_and(|n| n.is_empty()) {
                        out_notes.pop();
                    }
                    section.lyrics = out_slides.join("\n\n");
                    section.chords = out_chords;
                    section.line_languages = if out_langs.iter().all(|l| l.is_empty()) { Vec::new() } else { out_langs };
                    section.slide_notes = out_notes;
                }

                if song.has_end_slide && old_step < steps.len() {
                    step_map.push(new_steps.len() as u32);
                    new_steps.push(steps[old_step].clone());
                    new_captions.push(captions.get(old_step).cloned().unwrap_or_default());
                    new_langs.push(Vec::new());
                    new_bgs.push(song.step_backgrounds.get(old_step).cloned().flatten());
                }

                for timing in &mut song.step_timings {
                    if let Some(&mapped) = step_map.get(timing.step as usize) {
                        timing.step = mapped;
                    }
                }
                for cue in &mut song.cues {
                    for s in &mut cue.steps {
                        if let Some(&mapped) = step_map.get(*s as usize) {
                            *s = mapped;
                        }
                    }
                }
                *steps = new_steps;
                *captions = if new_captions.iter().all(String::is_empty) { Vec::new() } else { new_captions };
                *line_languages = if new_langs.iter().all(Vec::is_empty) { Vec::new() } else { new_langs };
                song.step_backgrounds = if new_bgs.iter().all(Option::is_none) { Vec::new() } else { new_bgs };
                let _: &[Section] = &song.sections;
                continue;
            }
            let at = |list: &[String], i: usize| list.get(i).cloned().unwrap_or_default();
            let mut fitted = (Vec::new(), Vec::new(), Vec::new());
            for (i, text) in steps.iter().enumerate() {
                for part in self.split(look, SlideText { text: text.clone(), parallel: at(parallel, i), caption: at(captions, i), line_languages: Vec::new() }) {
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
