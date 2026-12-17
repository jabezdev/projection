use std::sync::Arc;

use crate::scene::LyricStyle;
use crate::text::{layout, Fonts, TextLayout, TextStyle};

use super::LyricGeometry;

pub const MIN_SCALE: f32 = 0.7;
const MIN_SCALE_TWO_COLUMNS: f32 = 0.55;
const CAPTION_SCALE: f32 = 0.42;
const SECONDARY_SCALE: f32 = 0.78;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct SlideText {
    pub text: String,
    pub parallel: String,
    pub caption: String,
    pub line_languages: Vec<String>,
}

pub struct StyledLine {
    pub layout: Arc<TextLayout>,
    pub secondary: bool,
    pub y: f32,
}

pub struct Fitted {
    pub text: Arc<TextLayout>,
    pub styled_lines: Vec<StyledLine>,
    pub parallel: Option<Arc<TextLayout>>,
    pub caption: Option<Arc<TextLayout>>,
    pub body_height: f32,
    pub height: f32,
    pub fits: bool,
}

impl LyricGeometry {
    pub fn room(&self) -> f32 {
        (self.area.h - 2.0 * self.border - 2.0 * self.padding_y).max(1.0)
    }

    pub fn column_gap(&self) -> f32 {
        3.0 * self.padding_x
    }

    pub fn column_width(&self) -> f32 {
        ((self.text_width - self.column_gap()) / 2.0).max(1.0)
    }

    pub fn caption_style(&self) -> TextStyle {
        let size = self.text_style.size * CAPTION_SCALE;
        TextStyle { size, line_height: size * 1.25, weight: 600, italic: false, letter_spacing: 0.0, ..self.text_style.clone() }
    }

    pub fn caption_gap(&self) -> f32 {
        self.text_style.size * 0.25
    }
}

fn scaled(style: &TextStyle, scale: f32) -> TextStyle {
    TextStyle { size: style.size * scale, line_height: style.line_height * scale, letter_spacing: style.letter_spacing * scale, ..style.clone() }
}

fn shown(text: &str, caps: bool) -> String {
    if caps { text.to_uppercase() } else { text.to_string() }
}

pub fn has_secondary_languages(langs: &[String]) -> bool {
    if langs.is_empty() {
        return false;
    }
    let primary = langs.first().map(String::as_str).unwrap_or("");
    langs.iter().any(|l| !l.is_empty() && l != primary)
}

fn is_secondary(langs: &[String], index: usize) -> bool {
    let primary = langs.first().map(String::as_str).unwrap_or("");
    langs.get(index).map(String::as_str).is_some_and(|l| !l.is_empty() && l != primary)
}

fn measure(fonts: &Fonts, geometry: &LyricGeometry, caps: bool, slide: &SlideText, scale: f32) -> Fitted {
    let style = scaled(&geometry.text_style, scale);
    let two = !slide.parallel.trim().is_empty();
    let width = if two { geometry.column_width() } else { geometry.text_width };
    let caption = (!slide.caption.trim().is_empty()).then(|| Arc::new(layout(fonts, &slide.caption, &geometry.caption_style(), Some(geometry.text_width))));

    if !two && has_secondary_languages(&slide.line_languages) {
        let secondary_style = TextStyle { italic: true, weight: style.weight.min(600), ..scaled(&style, SECONDARY_SCALE) };
        let mut styled_lines = Vec::new();
        let mut y = 0.0f32;
        for (i, line) in slide.text.lines().enumerate() {
            let secondary = is_secondary(&slide.line_languages, i);
            let line_style = if secondary { &secondary_style } else { &style };
            let laid = Arc::new(layout(fonts, &shown(line, caps && !secondary), line_style, Some(width)));
            let h = laid.height;
            styled_lines.push(StyledLine { layout: laid, secondary, y });
            y += h;
        }
        let body_height = y;
        let height = body_height + caption.as_ref().map_or(0.0, |c| geometry.caption_gap() + c.height);
        let fits = height <= geometry.room() + 0.5;
        let text = styled_lines.first().map(|l| l.layout.clone()).unwrap_or_else(|| Arc::new(layout(fonts, "", &style, Some(width))));
        return Fitted { text, styled_lines, parallel: None, caption, body_height, height, fits };
    }

    let text = Arc::new(layout(fonts, &shown(&slide.text, caps), &style, Some(width)));
    let parallel = two.then(|| Arc::new(layout(fonts, &shown(&slide.parallel, caps), &style, Some(width))));
    let body_height = text.height.max(parallel.as_ref().map_or(0.0, |p| p.height));
    let height = body_height + caption.as_ref().map_or(0.0, |c| geometry.caption_gap() + c.height);
    let fits = height <= geometry.room() + 0.5;
    Fitted { text, styled_lines: Vec::new(), parallel, caption, body_height, height, fits }
}

pub fn fit(fonts: &Fonts, geometry: &LyricGeometry, caps: bool, slide: &SlideText) -> Fitted {
    let full = measure(fonts, geometry, caps, slide, 1.0);
    if full.fits || slide.text.trim().is_empty() {
        return full;
    }
    let min = if slide.parallel.trim().is_empty() { MIN_SCALE } else { MIN_SCALE_TWO_COLUMNS };
    let smallest = measure(fonts, geometry, caps, slide, min);
    if !smallest.fits {
        let mut scale = min;
        let mut last = smallest;
        for _ in 0..4 {
            scale *= (geometry.room() / last.height).sqrt().min(0.95);
            last = measure(fonts, geometry, caps, slide, scale);
            if last.fits {
                break;
            }
        }
        return Fitted { fits: false, ..last };
    }
    let (mut low, mut high, mut best) = (min, 1.0f32, smallest);
    for _ in 0..6 {
        let mid = (low + high) / 2.0;
        let candidate = measure(fonts, geometry, caps, slide, mid);
        if candidate.fits {
            low = mid;
            best = candidate;
        } else {
            high = mid;
        }
    }
    best
}

pub fn split_to_fit(fonts: &Fonts, style: &LyricStyle, size: (u32, u32), slide: &SlideText) -> Vec<SlideText> {
    let geometry = LyricGeometry::new(style, size);
    let fits_slide = |text: &str, parallel: &str, langs: &[String]| {
        fit(
            fonts,
            &geometry,
            style.caps,
            &SlideText { text: text.into(), parallel: parallel.into(), caption: slide.caption.clone(), line_languages: langs.to_vec() },
        )
        .fits
    };
    if fits_slide(&slide.text, &slide.parallel, &slide.line_languages) {
        return vec![slide.clone()];
    }
    if slide.parallel.trim().is_empty() {
        return pieces_with_langs(&slide.text, &slide.line_languages, &|t, l| fits_slide(t, "", l), 0)
            .into_iter()
            .map(|(text, line_languages)| SlideText { text, line_languages, ..slide.clone() })
            .collect();
    }
    let needed = pieces_with_langs(&slide.text, &[], &|t, _| fits_slide(t, "", &[]), 0)
        .len()
        .max(pieces_with_langs(&slide.parallel, &[], &|t, _| fits_slide("", t, &[]), 0).len())
        .max(2);
    let (texts, parallels) = (split_even(&slide.text, needed), split_even(&slide.parallel, needed));
    texts
        .into_iter()
        .zip(parallels)
        .map(|(text, parallel)| SlideText { text, parallel, caption: slide.caption.clone(), line_languages: Vec::new() })
        .collect()
}

type TextPiece = (String, Vec<String>);

fn pieces_with_langs(text: &str, langs: &[String], fits: &dyn Fn(&str, &[String]) -> bool, depth: usize) -> Vec<TextPiece> {
    if depth > 6 || fits(text, langs) {
        return vec![(text.to_string(), langs.to_vec())];
    }
    match halves_with_langs(text, langs) {
        Some(((a, la), (b, lb))) => {
            let mut out = pieces_with_langs(&a, &la, fits, depth + 1);
            out.extend(pieces_with_langs(&b, &lb, fits, depth + 1));
            out
        }
        None => vec![(text.to_string(), langs.to_vec())],
    }
}

fn halves_with_langs(text: &str, langs: &[String]) -> Option<(TextPiece, TextPiece)> {
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    if lines.len() >= 2 {
        let total: usize = lines.iter().map(|l| l.len()).sum();
        let (mut acc, mut cut) = (0, 1);
        let mut best = usize::MAX;
        for i in 1..lines.len() {
            acc += lines[i - 1].len();
            let off = acc.abs_diff(total - acc);
            if off < best {
                best = off;
                cut = i;
            }
        }
        let (la, lb) = if langs.is_empty() {
            (Vec::new(), Vec::new())
        } else {
            let split = cut.min(langs.len());
            (langs[..split].to_vec(), langs[split..].to_vec())
        };
        return Some(((lines[..cut].join("\n"), la), (lines[cut..].join("\n"), lb)));
    }
    let text = text.trim();
    let middle = text.len() / 2;
    let boundary = |marks: &[&str]| {
        marks
            .iter()
            .flat_map(|m| text.match_indices(m).map(move |(i, _)| i + m.len()))
            .filter(|&i| i > text.len() / 5 && i < text.len() * 4 / 5)
            .min_by_key(|&i| i.abs_diff(middle))
    };
    let cut = boundary(&[". ", "? ", "! ", "; ", ": "]).or_else(|| boundary(&[", "])).or_else(|| boundary(&[" "]))?;
    let (a, b) = text.split_at(cut);
    let (a, b) = (a.trim().to_string(), b.trim().to_string());
    (!a.is_empty() && !b.is_empty()).then(|| ((a, langs.to_vec()), (b, langs.to_vec())))
}

fn split_even(text: &str, parts: usize) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let total: usize = words.iter().map(|w| w.len() + 1).sum();
    let mut out = vec![String::new(); parts];
    let mut acc = 0;
    for word in words {
        let index = ((acc * parts) / total.max(1)).min(parts - 1);
        if !out[index].is_empty() {
            out[index].push(' ');
        }
        out[index].push_str(word);
        acc += word.len() + 1;
    }
    out
}
