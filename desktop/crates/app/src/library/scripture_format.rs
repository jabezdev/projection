use protocol::{OutputConfig, TextSpan, TextSpanKind, VerseNumberStyle};

pub(crate) struct FormattedSlides {
    pub steps: Vec<String>,
    pub parallel: Vec<String>,
    pub captions: Vec<String>,
    pub spans: Vec<Vec<TextSpan>>,
    pub parallel_spans: Vec<Vec<TextSpan>>,
}

fn verse_number_from_caption(caption: &str) -> Option<String> {
    let place = caption.split(" (").next()?.trim();
    let token = place.split_whitespace().last()?;
    let number = token.rsplit(':').next().unwrap_or(token);
    let digits: String = number.chars().take_while(|c| c.is_ascii_digit()).collect();
    (!digits.is_empty()).then_some(digits)
}

fn prefix_for(number: &str, style: VerseNumberStyle) -> String {
    match style {
        VerseNumberStyle::Hidden => String::new(),
        VerseNumberStyle::Inline | VerseNumberStyle::Superscript => format!("{number} "),
        VerseNumberStyle::Bracketed => format!("[{number}] "),
    }
}

fn strip_translation(caption: &str) -> String {
    caption.split(" (").next().unwrap_or(caption).trim().to_string()
}

fn filter_red(spans: &[TextSpan], enabled: bool) -> Vec<TextSpan> {
    if enabled {
        spans.to_vec()
    } else {
        spans.iter().copied().filter(|s| s.kind != TextSpanKind::RedLetter).collect()
    }
}

fn append_verse(
    target: &mut String,
    target_spans: &mut Vec<TextSpan>,
    verse_text: &str,
    verse_spans: &[TextSpan],
    prefix: &str,
) {
    if verse_text.is_empty() {
        return;
    }
    if !target.is_empty() {
        target.push(' ');
    }
    let base = target.chars().count();
    if !prefix.is_empty() {
        let num_len = prefix.trim_end().chars().count();
        target.push_str(prefix);
        if num_len > 0 {
            target_spans.push(TextSpan { start: base, end: base + num_len, kind: TextSpanKind::VerseNumber });
        }
    }
    let text_start = target.chars().count();
    target.push_str(verse_text);
    for span in verse_spans {
        target_spans.push(TextSpan { start: text_start + span.start, end: text_start + span.end, kind: span.kind });
    }
}

fn combine_caption(first: &str, last: &str, show_translation: bool) -> String {
    if first == last {
        return if show_translation { first.to_string() } else { strip_translation(first) };
    }
    let suffix = first.find(" (").map(|i| &first[i..]).unwrap_or("");
    let start_place = first.split(" (").next().unwrap_or(first).trim();
    let end_num = verse_number_from_caption(last).unwrap_or_default();
    let combined = if end_num.is_empty() {
        start_place.to_string()
    } else {
        format!("{start_place}–{end_num}")
    };
    if show_translation && !suffix.is_empty() {
        format!("{combined}{suffix}")
    } else {
        combined
    }
}

pub(crate) fn format_scripture(
    steps: &[String],
    parallel: &[String],
    captions: &[String],
    spans: &[Vec<TextSpan>],
    parallel_spans: &[Vec<TextSpan>],
    config: &OutputConfig,
    keep_translation_name: bool,
) -> FormattedSlides {
    let show_translation = config.show_translation_name || keep_translation_name;
    let group_size = (config.verses_per_slide as usize).clamp(1, 5);
    let num_style = if group_size > 1 && config.verse_numbers == VerseNumberStyle::Hidden {
        VerseNumberStyle::Superscript
    } else {
        config.verse_numbers
    };
    let has_parallel = !parallel.is_empty();

    let mut out = FormattedSlides {
        steps: Vec::new(),
        parallel: Vec::new(),
        captions: Vec::new(),
        spans: Vec::new(),
        parallel_spans: Vec::new(),
    };

    let mut i = 0;
    while i < steps.len() {
        let end = (i + group_size).min(steps.len());
        let mut text = String::new();
        let mut par = String::new();
        let mut t_spans = Vec::new();
        let mut p_spans = Vec::new();
        let first_cap = captions.get(i).map(String::as_str).unwrap_or("");
        let last_cap = captions.get(end - 1).map(String::as_str).unwrap_or(first_cap);

        for (idx, step_text) in steps.iter().enumerate().take(end).skip(i) {
            let cap = captions.get(idx).map(String::as_str).unwrap_or("");
            let prefix = verse_number_from_caption(cap)
                .map(|n| prefix_for(&n, num_style))
                .unwrap_or_default();
            let raw_t = spans.get(idx).map(Vec::as_slice).unwrap_or(&[]);
            let raw_p = parallel_spans.get(idx).map(Vec::as_slice).unwrap_or(&[]);
            append_verse(&mut text, &mut t_spans, step_text, &filter_red(raw_t, config.red_letter), &prefix);
            if has_parallel {
                let p_text = parallel.get(idx).map(String::as_str).unwrap_or("");
                append_verse(&mut par, &mut p_spans, p_text, &filter_red(raw_p, config.red_letter), &prefix);
            }
        }

        out.steps.push(text);
        if has_parallel {
            out.parallel.push(par);
        }
        out.captions.push(combine_caption(first_cap, last_cap, show_translation));
        out.spans.push(t_spans);
        out.parallel_spans.push(p_spans);
        i = end;
    }

    if out.spans.iter().all(Vec::is_empty) {
        out.spans.clear();
    }
    if out.parallel_spans.iter().all(Vec::is_empty) {
        out.parallel_spans.clear();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_verses_and_shifts_red_letter_and_verse_number_spans() {
        let steps = vec!["For God so loved".into(), "For God sent not".into()];
        let captions = vec!["John 3:16 (KJV)".into(), "John 3:17 (KJV)".into()];
        let spans = vec![
            vec![TextSpan { start: 0, end: 16, kind: TextSpanKind::RedLetter }],
            vec![TextSpan { start: 0, end: 16, kind: TextSpanKind::RedLetter }],
        ];
        let cfg = OutputConfig {
            verse_numbers: VerseNumberStyle::Superscript,
            red_letter: true,
            verses_per_slide: 2,
            show_translation_name: false,
            ..OutputConfig::default()
        };
        let formatted = format_scripture(&steps, &[], &captions, &spans, &[], &cfg, false);
        assert_eq!(formatted.steps.len(), 1);
        assert_eq!(formatted.steps[0], "16 For God so loved 17 For God sent not");
        assert_eq!(formatted.captions[0], "John 3:16–17");
        assert_eq!(
            formatted.spans[0],
            vec![
                TextSpan { start: 0, end: 2, kind: TextSpanKind::VerseNumber },
                TextSpan { start: 3, end: 19, kind: TextSpanKind::RedLetter },
                TextSpan { start: 20, end: 22, kind: TextSpanKind::VerseNumber },
                TextSpan { start: 23, end: 39, kind: TextSpanKind::RedLetter },
            ]
        );
    }

    #[test]
    fn hides_red_letter_when_disabled_and_keeps_translation_name_when_licensed() {
        let steps = vec!["For God so loved".into()];
        let captions = vec!["John 3:16 (NIV)".into()];
        let spans = vec![vec![TextSpan { start: 0, end: 16, kind: TextSpanKind::RedLetter }]];
        let cfg = OutputConfig {
            red_letter: false,
            show_translation_name: false,
            ..OutputConfig::default()
        };
        let formatted = format_scripture(&steps, &[], &captions, &spans, &[], &cfg, true);
        assert!(formatted.spans.is_empty());
        assert_eq!(formatted.captions[0], "John 3:16 (NIV)");
    }
}
