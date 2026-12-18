use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use protocol::model::{split_slides, ItemContent, SongLook};
use protocol::{LiveService, OutputConfig, OutputDef, OutputsConfig, SessionItemKind, MAIN_AUDIENCE};

use crate::output::scene::lyric_style;
use render_engine::{split_to_fit_with_lines, Fonts, LyricStyle, SlideText};

const DEFAULT_MEASURE_SIZE: (u32, u32) = (1920, 1080);
const CACHE_LIMIT: usize = 4000;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct StyleKey {
    output_id: String,
    look: Option<String>,
    size: (u32, u32),
    max_lines: u32,
}

#[derive(Default)]
struct FitState {
    styles: HashMap<StyleKey, LyricStyle>,
    splits: HashMap<(StyleKey, SlideText), Vec<SlideText>>,
}

#[derive(Default)]
pub struct Fitter {
    fonts: OnceLock<Arc<Fonts>>,
    state: Mutex<FitState>,
    config: Mutex<OutputConfig>,
    outputs: Mutex<OutputsConfig>,
    sizes: Mutex<HashMap<String, (u32, u32)>>,
}

impl Fitter {
    pub fn set_fonts(&self, fonts: Arc<Fonts>) {
        let _ = self.fonts.set(fonts);
    }

    pub fn set_config(&self, config: &OutputConfig) -> bool {
        let old = self.config.lock().expect("fitter poisoned").clone();
        *self.config.lock().expect("fitter poisoned") = config.clone();
        let changed = primary_fit_signature(&old, &self.outputs.lock().expect("fitter poisoned"), &self.sizes.lock().expect("fitter poisoned"))
            != primary_fit_signature(config, &self.outputs.lock().expect("fitter poisoned"), &self.sizes.lock().expect("fitter poisoned"))
            || old.bible_looks != config.bible_looks
            || old.looks != config.looks
            || old.default_look != config.default_look;
        if changed {
            let mut state = self.state.lock().expect("fitter poisoned");
            state.styles.clear();
            state.splits.clear();
        }
        changed
    }

    pub fn set_outputs(&self, outputs: &OutputsConfig) -> bool {
        let config = self.config.lock().expect("fitter poisoned").clone();
        let sizes = self.sizes.lock().expect("fitter poisoned").clone();
        let mut current = self.outputs.lock().expect("fitter poisoned");
        let old_sig = primary_fit_signature(&config, &current, &sizes);
        let new_sig = primary_fit_signature(&config, outputs, &sizes);
        let any_changed = *current != *outputs;
        *current = outputs.clone();
        drop(current);
        if any_changed {
            let mut state = self.state.lock().expect("fitter poisoned");
            state.styles.clear();
            state.splits.clear();
        }
        old_sig != new_sig
    }

    pub fn set_output_size(&self, output_id: &str, size: (u32, u32)) -> bool {
        if size.0 == 0 || size.1 == 0 {
            return false;
        }
        let mut sizes = self.sizes.lock().expect("fitter poisoned");
        if sizes.get(output_id) == Some(&size) {
            return false;
        }
        sizes.insert(output_id.to_string(), size);
        drop(sizes);
        let mut state = self.state.lock().expect("fitter poisoned");
        state.styles.retain(|k, _| k.output_id != output_id);
        state.splits.retain(|(k, _), _| k.output_id != output_id);
        output_id == MAIN_AUDIENCE
    }

    pub fn output_size(&self, output_id: &str) -> (u32, u32) {
        self.sizes.lock().expect("fitter poisoned").get(output_id).copied().unwrap_or(DEFAULT_MEASURE_SIZE)
    }

    pub fn fit_for_output(
        &self,
        output: &OutputDef,
        size: (u32, u32),
        song: Option<&SongLook>,
        bible_look: Option<&str>,
        slide: SlideText,
    ) -> Vec<SlideText> {
        let Some(fonts) = self.fonts.get() else { return vec![slide] };
        let effective_size = inset_size(size, output.inset);
        let look_key = look_cache_key(output.look.as_deref(), song, bible_look);
        let key = StyleKey {
            output_id: output.id.clone(),
            look: look_key,
            size: effective_size,
            max_lines: output.max_lines,
        };
        let mut state = self.state.lock().expect("fitter poisoned");
        let cache_key = (key.clone(), slide);
        if let Some(found) = state.splits.get(&cache_key) {
            return found.clone();
        }
        let style = state.styles.entry(key).or_insert_with(|| {
            let config = self.config.lock().expect("fitter poisoned");
            let looked = resolve_output_config(&config, output, song, bible_look);
            lyric_style(&looked)
        }).clone();
        let parts = split_to_fit_with_lines(fonts, &style, effective_size, output.max_lines, &cache_key.1);
        if state.splits.len() > CACHE_LIMIT {
            state.splits.clear();
        }
        state.splits.insert(cache_key, parts.clone());
        parts
    }

    pub fn apply(&self, live: &mut LiveService) {
        if self.fonts.get().is_none() {
            return;
        }
        let primary = self
            .outputs
            .lock()
            .expect("fitter poisoned")
            .get(MAIN_AUDIENCE)
            .cloned()
            .unwrap_or_else(|| OutputDef::new(MAIN_AUDIENCE, "Projection", protocol::OutputKind::Audience));
        let size = self.output_size(&primary.id);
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
            let bible_look = looks.get(&item.id).map(String::as_str);
            let SessionItemKind::Text { steps, parallel, captions } = &mut item.kind else { continue };
            if let Some(song) = item.song.as_mut() {
                let song_look = song.look.clone();
                for section in &mut song.sections {
                    let slides: Vec<String> = split_slides(&section.lyrics)
                        .into_iter()
                        .flat_map(|text| self.fit_for_output(&primary, size, song_look.as_ref(), None, SlideText { text, ..Default::default() }))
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
                let slide = SlideText { text: text.clone(), parallel: at(parallel, i), caption: at(captions, i) };
                for part in self.fit_for_output(&primary, size, None, bible_look, slide) {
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

pub fn resolve_output_config(config: &OutputConfig, output: &OutputDef, song: Option<&SongLook>, bible_look: Option<&str>) -> OutputConfig {
    if let Some(id) = output.look.as_deref().filter(|id| !id.trim().is_empty()) {
        if let Some(look) = config.look(id).or_else(|| config.bible_looks.iter().find(|l| l.id == id)) {
            return config.with_changes(&look.changes);
        }
    }
    match (bible_look, song) {
        (Some(id), _) => config.with_bible_look(Some(id)),
        (None, Some(song)) => config.for_song(Some(song)),
        (None, None) => config.for_song(None),
    }
}

fn inset_size((w, h): (u32, u32), inset_percent: f64) -> (u32, u32) {
    let frac = (1.0 - 2.0 * (inset_percent.clamp(0.0, 30.0) / 100.0)).max(0.2);
    (((w as f64) * frac).round().max(64.0) as u32, ((h as f64) * frac).round().max(64.0) as u32)
}

fn look_cache_key(output_look: Option<&str>, song: Option<&SongLook>, bible_look: Option<&str>) -> Option<String> {
    if let Some(id) = output_look.filter(|id| !id.trim().is_empty()) {
        return Some(format!("out:{id}"));
    }
    if let Some(id) = bible_look {
        return Some(format!("bible:{id}"));
    }
    match song {
        Some(l) if !l.changes.is_empty() => Some(format!("song:{}", serde_json::to_string(l).unwrap_or_default())),
        Some(SongLook { id: Some(id), .. }) => Some(format!("look:{id}")),
        _ => None,
    }
}

#[derive(PartialEq, Eq)]
struct FitSig {
    font: String,
    size: u32,
    weight: u16,
    italic: bool,
    caps: bool,
    margin_x: u32,
    margin_y: u32,
    line_height: u32,
    letter_spacing: u32,
    border: u32,
    canvas: (u32, u32),
    max_lines: u32,
    look: Option<String>,
}

fn primary_fit_signature(config: &OutputConfig, outputs: &OutputsConfig, sizes: &HashMap<String, (u32, u32)>) -> FitSig {
    let primary = outputs
        .get(MAIN_AUDIENCE)
        .cloned()
        .unwrap_or_else(|| OutputDef::new(MAIN_AUDIENCE, "Projection", protocol::OutputKind::Audience));
    let looked = resolve_output_config(config, &primary, None, None);
    let style = lyric_style(&looked);
    let canvas = inset_size(sizes.get(MAIN_AUDIENCE).copied().unwrap_or(DEFAULT_MEASURE_SIZE), primary.inset);
    FitSig {
        font: style.font,
        size: style.size.to_bits(),
        weight: style.weight,
        italic: style.italic,
        caps: style.caps,
        margin_x: style.margin_x.to_bits(),
        margin_y: style.margin_y.to_bits(),
        line_height: style.line_height.to_bits(),
        letter_spacing: style.letter_spacing.to_bits(),
        border: style.border.to_bits(),
        canvas,
        max_lines: primary.max_lines,
        look: primary.look,
    }
}
