use std::sync::Arc;

use crate::scene::{CaptionPosition, LyricStyle, SlideSpan, SlideSpanKind};
use crate::text::{layout, layout_styled, Fonts, StyledKind, StyledRange, TextLayout, TextStyle};

use super::LyricGeometry;

pub const MIN_SCALE: f32 = 0.7;
const MIN_SCALE_TWO_COLUMNS: f32 = 0.55;
const CAPTION_SCALE: f32 = 0.42;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct SlideText {
    pub text: String,
    pub parallel: String,
    pub caption: String,
    pub spans: Vec<SlideSpan>,
    pub parallel_spans: Vec<SlideSpan>,
}

pub struct Fitted {
    pub text: Arc<TextLayout>,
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

fn styled_ranges(spans: &[SlideSpan], superscript: bool) -> Vec<StyledRange> {
    spans
        .iter()
        .map(|s| StyledRange {
            start: s.start,
            end: s.end,
            kind: match s.kind {
                SlideSpanKind::RedLetter => StyledKind::RedLetter,
                SlideSpanKind::VerseNumber if superscript => StyledKind::SuperscriptVerseNumber,
                SlideSpanKind::VerseNumber => StyledKind::VerseNumber,
            },
        })
        .collect()
}

fn measure(fonts: &Fonts, geometry: &LyricGeometry, caps: bool, superscript: bool, caption_pos: CaptionPosition, slide: &SlideText, scale: f32) -> Fitted {
    let style = scaled(&geometry.text_style, scale);
    let two = !slide.parallel.trim().is_empty();
    let width = if two { geometry.column_width() } else { geometry.text_width };
    let text_ranges = styled_ranges(&slide.spans, superscript);
    let parallel_ranges = styled_ranges(&slide.parallel_spans, superscript);
    let text = Arc::new(layout_styled(fonts, &shown(&slide.text, caps), &style, Some(width), &text_ranges));
    let parallel = two.then(|| Arc::new(layout_styled(fonts, &shown(&slide.parallel, caps), &style, Some(width), &parallel_ranges)));
    let caption = (caption_pos != CaptionPosition::Hidden && !slide.caption.trim().is_empty())
        .then(|| Arc::new(layout(fonts, &slide.caption, &geometry.caption_style(), Some(geometry.text_width))));
    let body_height = text.height.max(parallel.as_ref().map_or(0.0, |p| p.height));
    let height = body_height + caption.as_ref().map_or(0.0, |c| geometry.caption_gap() + c.height);
    let fits = height <= geometry.room() + 0.5;
    Fitted { text, parallel, caption, body_height, height, fits }
}

pub fn fit(fonts: &Fonts, geometry: &LyricGeometry, caps: bool, superscript: bool, caption_pos: CaptionPosition, slide: &SlideText) -> Fitted {
    let full = measure(fonts, geometry, caps, superscript, caption_pos, slide, 1.0);
    if full.fits || slide.text.trim().is_empty() {
        return full;
    }
    let min = if slide.parallel.trim().is_empty() { MIN_SCALE } else { MIN_SCALE_TWO_COLUMNS };
    let smallest = measure(fonts, geometry, caps, superscript, caption_pos, slide, min);
    if !smallest.fits {
        let mut scale = min;
        let mut last = smallest;
        for _ in 0..4 {
            scale *= (geometry.room() / last.height).sqrt().min(0.95);
            last = measure(fonts, geometry, caps, superscript, caption_pos, slide, scale);
            if last.fits {
                break;
            }
        }
        return Fitted { fits: false, ..last };
    }
    let (mut low, mut high, mut best) = (min, 1.0f32, smallest);
    for _ in 0..6 {
        let mid = (low + high) / 2.0;
        let candidate = measure(fonts, geometry, caps, superscript, caption_pos, slide, mid);
        if candidate.fits {
            low = mid;
            best = candidate;
        } else {
            high = mid;
        }
    }
    best
}

fn slice_spans(spans: &[SlideSpan], char_start: usize, char_end: usize) -> Vec<SlideSpan> {
    spans
        .iter()
        .filter_map(|s| {
            let a = s.start.max(char_start);
            let b = s.end.min(char_end);
            (a < b).then_some(SlideSpan { start: a - char_start, end: b - char_start, kind: s.kind })
        })
        .collect()
}

pub fn split_to_fit(fonts: &Fonts, style: &LyricStyle, size: (u32, u32), slide: &SlideText) -> Vec<SlideText> {
    let geometry = LyricGeometry::new(style, size);
    let fits = |text: &str, spans: &[SlideSpan], parallel: &str, pspans: &[SlideSpan]| {
        fit(
            fonts,
            &geometry,
            style.caps,
            style.superscript_verse_numbers,
            style.caption_position,
            &SlideText { text: text.into(), parallel: parallel.into(), caption: slide.caption.clone(), spans: spans.to_vec(), parallel_spans: pspans.to_vec() },
        )
        .fits
    };
    if fits(&slide.text, &slide.spans, &slide.parallel, &slide.parallel_spans) {
        return vec![slide.clone()];
    }
    if slide.parallel.trim().is_empty() {
        return pieces(&slide.text, &slide.spans, &|t, s| fits(t, s, "", &[]), 0)
            .into_iter()
            .map(|(text, spans)| SlideText { text, spans, parallel: String::new(), parallel_spans: Vec::new(), caption: slide.caption.clone() })
            .collect();
    }
    let needed = pieces(&slide.text, &slide.spans, &|t, s| fits(t, s, "", &[]), 0)
        .len()
        .max(pieces(&slide.parallel, &slide.parallel_spans, &|t, s| fits("", &[], t, s), 0).len())
        .max(2);
    let texts = split_even(&slide.text, &slide.spans, needed);
    let parallels = split_even(&slide.parallel, &slide.parallel_spans, needed);
    texts
        .into_iter()
        .zip(parallels)
        .map(|((text, spans), (parallel, parallel_spans))| SlideText { text, parallel, caption: slide.caption.clone(), spans, parallel_spans })
        .collect()
}

type Chunk = (String, Vec<SlideSpan>);

fn pieces(text: &str, spans: &[SlideSpan], fits: &dyn Fn(&str, &[SlideSpan]) -> bool, depth: usize) -> Vec<Chunk> {
    if depth > 6 || fits(text, spans) {
        return vec![(text.to_string(), spans.to_vec())];
    }
    match halves(text, spans) {
        Some(((a, sa), (b, sb))) => {
            let mut out = pieces(&a, &sa, fits, depth + 1);
            out.extend(pieces(&b, &sb, fits, depth + 1));
            out
        }
        None => vec![(text.to_string(), spans.to_vec())],
    }
}

fn halves(text: &str, spans: &[SlideSpan]) -> Option<(Chunk, Chunk)> {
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
        let a = lines[..cut].join("\n");
        let b = lines[cut..].join("\n");
        let a_chars = a.chars().count();
        let b_start = a_chars + 1;
        let b_chars = b.chars().count();
        return Some(((a, slice_spans(spans, 0, a_chars)), (b, slice_spans(spans, b_start, b_start + b_chars))));
    }
    let trimmed = text.trim();
    let lead_chars = text[..text.len() - text.trim_start().len()].chars().count();
    let middle = trimmed.len() / 2;
    let boundary = |marks: &[&str]| {
        marks
            .iter()
            .flat_map(|m| trimmed.match_indices(m).map(move |(i, _)| i + m.len()))
            .filter(|&i| i > trimmed.len() / 5 && i < trimmed.len() * 4 / 5)
            .min_by_key(|&i| i.abs_diff(middle))
    };
    let cut = boundary(&[". ", "? ", "! ", "; ", ": "]).or_else(|| boundary(&[", "])).or_else(|| boundary(&[" "]))?;
    let (raw_a, raw_b) = trimmed.split_at(cut);
    let a = raw_a.trim();
    let b = raw_b.trim();
    if a.is_empty() || b.is_empty() {
        return None;
    }
    let a_start = lead_chars;
    let a_end = a_start + a.chars().count();
    let b_lead = raw_b.len() - raw_b.trim_start().len();
    let b_start = lead_chars + raw_a.chars().count() + raw_b[..b_lead].chars().count();
    let b_end = b_start + b.chars().count();
    Some(((a.to_string(), slice_spans(spans, a_start, a_end)), (b.to_string(), slice_spans(spans, b_start, b_end))))
}

fn split_even(text: &str, spans: &[SlideSpan], parts: usize) -> Vec<(String, Vec<SlideSpan>)> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let total: usize = words.iter().map(|w| w.len() + 1).sum();
    let mut out: Vec<String> = vec![String::new(); parts];
    let mut bounds: Vec<(usize, usize)> = vec![(usize::MAX, 0); parts];
    let mut acc = 0;
    let mut cursor = 0usize;
    let full_chars: Vec<char> = text.chars().collect();
    for word in words {
        let wlen = word.chars().count();
        while cursor < full_chars.len() && full_chars[cursor].is_whitespace() {
            cursor += 1;
        }
        let start = cursor;
        cursor += wlen;
        let index = ((acc * parts) / total.max(1)).min(parts - 1);
        if !out[index].is_empty() {
            out[index].push(' ');
        }
        out[index].push_str(word);
        bounds[index].0 = bounds[index].0.min(start);
        bounds[index].1 = bounds[index].1.max(cursor);
        acc += word.len() + 1;
    }
    out.into_iter()
        .zip(bounds)
        .map(|(chunk, (s, e))| {
            let chunk_spans = if s < e { slice_spans(spans, s, e) } else { Vec::new() };
            (chunk, chunk_spans)
        })
        .collect()
}
