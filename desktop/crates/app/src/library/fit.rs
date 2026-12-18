use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use protocol::model::split_slides;
use protocol::model::{ItemContent, SongLook};
use protocol::{LiveService, OutputConfig, SessionItemKind, TextSpan, TextSpanKind};

use crate::library::scripture_format::format_scripture;
use crate::output::scene::lyric_style;
use render_engine::{split_to_fit, Fonts, LyricStyle, SlideSpan, SlideSpanKind, SlideText};

const MEASURE_SIZE: (u32, u32) = (1920, 1080);
const CACHE_LIMIT: usize = 4000;

type Styles = HashMap<Option<String>, LyricStyle>;
type Splits = HashMap<(Option<String>, SlideText), Vec<SlideText>>;

fn to_slide_spans(spans: &[TextSpan]) -> Vec<SlideSpan> {
    spans
        .iter()
        .map(|s| SlideSpan {
            start: s.start,
            end: s.end,
            kind: match s.kind {
                TextSpanKind::RedLetter => SlideSpanKind::RedLetter,
                TextSpanKind::VerseNumber => SlideSpanKind::VerseNumber,
            },
        })
        .collect()
}

fn from_slide_spans(spans: &[SlideSpan]) -> Vec<TextSpan> {
    spans
        .iter()
        .map(|s| TextSpan {
            start: s.start,
            end: s.end,
            kind: match s.kind {
                SlideSpanKind::RedLetter => TextSpanKind::RedLetter,
                SlideSpanKind::VerseNumber => TextSpanKind::VerseNumber,
            },
        })
        .collect()
}

#[derive(Default)]
pub struct Fitter {
    fonts: OnceLock<Arc<Fonts>>,
    bibles: OnceLock<Arc<bible::Bibles>>,
    state: Mutex<(Styles, Splits)>,
    config: Mutex<OutputConfig>,
}

impl Fitter {
    pub fn set_fonts(&self, fonts: Arc<Fonts>) {
        let _ = self.fonts.set(fonts);
    }

    pub fn set_bibles(&self, bibles: Arc<bible::Bibles>) {
        let _ = self.bibles.set(bibles);
    }

    pub fn set_config(&self, config: &OutputConfig) -> bool {
        let bible = config.bible_looks.iter().map(|l| (Some(l.id.clone()), config.with_bible_look(Some(&l.id))));
        let songs = config.looks.iter().map(|l| (Some(format!("look:{}", l.id)), config.for_song(Some(&SongLook { id: Some(l.id.clone()), changes: Default::default() }))));
        let styles: Styles = std::iter::once((None, config.for_song(None))).chain(bible).chain(songs).map(|(key, c)| (key, lyric_style(&c))).collect();
        let old_cfg = self.config.lock().expect("fitter poisoned").clone();
        *self.config.lock().expect("fitter poisoned") = config.clone();
        let mut state = self.state.lock().expect("fitter poisoned");
        let same = state.0.len() == styles.len()
            && styles.iter().all(|(k, s)| state.0.get(k).is_some_and(|old| fit_fields(old) == fit_fields(s)))
            && scripture_fields(&old_cfg) == scripture_fields(config);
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
        let base_config = self.config.lock().expect("fitter poisoned").clone();
        let scriptures: HashMap<String, (Option<String>, String, Option<String>)> = live
            .service
            .items
            .iter()
            .filter_map(|i| match &i.content {
                ItemContent::Scripture { look, translation, parallel, .. } => {
                    Some((i.id.clone(), (look.clone(), translation.clone(), parallel.clone())))
                }
                _ => None,
            })
            .collect();
        for item in &mut live.items {
            let scripture = scriptures.get(&item.id);
            let look = scripture.and_then(|(l, ..)| l.as_deref());
            let SessionItemKind::Text { steps, parallel, captions, spans, parallel_spans } = &mut item.kind else { continue };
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
            if let Some((_, tr, par)) = scripture {
                let keep_name = self.bibles.get().is_some_and(|b| {
                    b.is_licensed(tr) || par.as_deref().is_some_and(|p| b.is_licensed(p))
                });
                let effective = base_config.with_bible_look(look);
                let formatted = format_scripture(steps, parallel, captions, spans, parallel_spans, &effective, keep_name);
                *steps = formatted.steps;
                *parallel = formatted.parallel;
                *captions = formatted.captions;
                *spans = formatted.spans;
                *parallel_spans = formatted.parallel_spans;
            }
            let at = |list: &[String], i: usize| list.get(i).cloned().unwrap_or_default();
            let at_s = |list: &[Vec<TextSpan>], i: usize| list.get(i).map(|s| to_slide_spans(s)).unwrap_or_default();
            let mut fitted = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
            for (i, text) in steps.iter().enumerate() {
                let slide = SlideText {
                    text: text.clone(),
                    parallel: at(parallel, i),
                    caption: at(captions, i),
                    spans: at_s(spans, i),
                    parallel_spans: at_s(parallel_spans, i),
                };
                for part in self.split(look, slide) {
                    fitted.0.push(part.text);
                    fitted.1.push(part.parallel);
                    fitted.2.push(part.caption);
                    fitted.3.push(from_slide_spans(&part.spans));
                    fitted.4.push(from_slide_spans(&part.parallel_spans));
                }
            }
            let had_parallel = !parallel.is_empty();
            let had_captions = !captions.is_empty();
            *steps = fitted.0;
            *parallel = if had_parallel { fitted.1 } else { Vec::new() };
            *captions = if had_captions { fitted.2 } else { Vec::new() };
            *spans = if fitted.3.iter().all(Vec::is_empty) { Vec::new() } else { fitted.3 };
            *parallel_spans = if fitted.4.iter().all(Vec::is_empty) { Vec::new() } else { fitted.4 };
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

fn scripture_fields(c: &OutputConfig) -> Vec<(String, String)> {
    let mut out = vec![
        ("verse_numbers".into(), format!("{:?}", c.verse_numbers)),
        ("red_letter".into(), c.red_letter.to_string()),
        ("show_translation_name".into(), c.show_translation_name.to_string()),
        ("verses_per_slide".into(), c.verses_per_slide.to_string()),
        ("reference_position".into(), format!("{:?}", c.reference_position)),
    ];
    for l in &c.bible_looks {
        for k in ["verseNumbers", "redLetter", "showTranslationName", "versesPerSlide", "referencePosition"] {
            if let Some(v) = l.changes.get(k) {
                out.push((format!("{}:{k}", l.id), v.clone()));
            }
        }
    }
    out
}

fn fit_fields(style: &LyricStyle) -> (String, u32, u16, bool, bool, u32, u32, u32, u32, u32, bool, u8) {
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
        style.superscript_verse_numbers,
        style.caption_position as u8,
    )
}
