use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::paint::Rgba;
use crate::scene::{ConfidenceGroup, ConfidenceStyle};
use crate::text::{layout, Fonts, TextAlign, TextLayout, TextStyle};

use super::*;

pub(super) struct Row {
    pub(super) group: usize,
    pub(super) line: usize,
    pub(super) top: f32,
    pub(super) height: f32,
    pub(super) text: Arc<TextLayout>,
}

pub(super) struct Section {
    pub(super) top: f32,
    pub(super) height: f32,
    pub(super) color: Rgba,
    pub(super) label: Arc<TextLayout>,
}

pub(super) struct Header {
    pub(super) item: usize,
    pub(super) top: f32,
    pub(super) title: Arc<TextLayout>,
}

pub(super) struct Card {
    pub(super) item: usize,
    pub(super) group: Option<usize>,
    pub(super) x: f32,
    pub(super) width: f32,
    pub(super) text: Arc<TextLayout>,
    pub(super) color: Rgba,
    pub(super) code: bool,
}

pub(super) type LayoutKey = (Vec<ConfidenceGroup>, f32, ConfidenceStyle, (u32, u32));

pub(super) struct Layout {
    pub(super) size: (u32, u32),
    pub(super) groups: Vec<ConfidenceGroup>,
    pub(super) scale: f32,
    pub(super) style: ConfidenceStyle,
    pub(super) rows: Vec<Row>,
    pub(super) sections: Vec<Section>,
    pub(super) headers: Vec<Header>,
    pub(super) items: Vec<usize>,
    pub(super) cards: Vec<Card>,
    pub(super) tape_width: f32,
    pub(super) waiting: Option<Arc<TextLayout>>,
}

#[derive(Default)]
pub(super) struct TextCache {
    pub(super) metrics: Option<(u32, u32, ConfidenceStyle)>,
    pub(super) entries: HashMap<(u8, String), Arc<TextLayout>>,
}

pub(super) fn build_layout(fonts: &Fonts, cache: &Mutex<TextCache>, groups: &[ConfidenceGroup], scale: f32, style: &ConfidenceStyle, size: (u32, u32)) -> Layout {
    let m = Metrics::new(size, style);
    let cq = m.cq;
    let mut cache = cache.lock().expect("text cache poisoned");
    let metrics = Some((size.0, scale.to_bits(), style.clone()));
    if cache.metrics != metrics {
        *cache = TextCache { metrics, entries: HashMap::new() };
    }
    let mut previous = std::mem::take(&mut cache.entries);
    let entries = &mut cache.entries;
    let mut shape = |kind: u8, text: &str, make: &dyn Fn() -> TextLayout| -> Arc<TextLayout> {
        let key = (kind, text.to_string());
        let laid = previous.remove(&key).or_else(|| entries.get(&key).cloned()).unwrap_or_else(|| Arc::new(make()));
        entries.insert(key, laid.clone());
        laid
    };
    let lyric = TextStyle { weight: style.weight, line_height: style.line_height * scale * cq, ..TextStyle::new(&style.font, scale * cq) };
    let label_style = TextStyle { weight: 800, line_height: 3.4 * cq, ..TextStyle::new(UI_FONT, 2.8 * cq) };
    let header_style = TextStyle { weight: 700, line_height: 3.4 * cq, ..TextStyle::new(UI_FONT, 2.6 * cq) };
    let code_style = TextStyle { weight: 800, line_height: 3.8 * cq, ..TextStyle::new(UI_FONT, 3.2 * cq) };
    let title_style = TextStyle { weight: 600, line_height: 3.0 * cq, ..TextStyle::new(UI_FONT, 2.3 * cq) };
    let label_room = m.aside() - 1.4 * cq;
    let mut rows = Vec::new();
    let mut sections = Vec::new();
    let mut headers = Vec::new();
    let mut items = Vec::new();
    let mut cards = Vec::new();
    let mut top = m.lead();
    let mut tape_x = 0.0;
    let mut item = 0;
    let mut card = |item: usize, group: Option<usize>, text: Arc<TextLayout>, color: Rgba, code: bool, pad: f32| {
        let width = (text.width + 2.0 * pad).max(if code { 8.0 * cq } else { 0.0 });
        cards.push(Card { item, group, x: tape_x, width, text, color, code });
        tape_x += width;
    };
    for (index, group) in groups.iter().enumerate() {
        let starts = index == 0 || groups[index - 1].item != group.item || group.item.is_empty();
        if index > 0 {
            item += usize::from(starts);
            top += m.gap();
        }
        items.push(item);
        let titled = starts && !group.media && !group.title.is_empty();
        if titled {
            let title = shape(4, &group.title, &|| ellipsize(fonts, &group.title, &title_style, 30.0 * cq));
            card(item, None, title, group.color, false, 1.5 * cq);
            if style.titles {
                let text = if style.caps { group.title.to_uppercase() } else { group.title.clone() };
                headers.push(Header { item, top, title: shape(5, &text, &|| ellipsize(fonts, &text, &header_style, m.text_width())) });
                top += m.header();
            }
        }
        let section_top = top;
        for (line, text) in group.lines.iter().enumerate() {
            let shown = if style.caps { text.to_uppercase() } else { text.clone() };
            let laid = shape(1, &shown, &|| layout(fonts, &shown, &lyric, Some(m.text_width())));
            let height = 2.0 * m.row_pad() + laid.height;
            rows.push(Row { group: index, line, top, height, text: laid });
            top += height;
        }
        sections.push(Section {
            top: section_top,
            height: top - section_top,
            color: group.color,
            label: shape(2, &group.code, &|| fit(fonts, &group.code, &label_style, label_room)),
        });
        if group.media {
            let text = shape(4, &group.title, &|| ellipsize(fonts, &group.title, &title_style, 30.0 * cq));
            card(item, Some(index), text, group.color, false, 1.5 * cq);
        } else {
            card(item, Some(index), shape(3, &group.code, &|| layout(fonts, &group.code, &code_style, None)), group.color, true, 1.8 * cq);
        }
    }
    let waiting = groups.is_empty().then(|| {
        let style = TextStyle { weight: 600, line_height: 5.0 * cq, align: TextAlign::Center, ..TextStyle::new(UI_FONT, 3.6 * cq) };
        Arc::new(layout(fonts, "Waiting for the next cue", &style, Some(m.w)))
    });
    Layout { size, groups: groups.to_vec(), scale, style: style.clone(), rows, sections, headers, items, cards, tape_width: tape_x, waiting }
}

fn fit(fonts: &Fonts, text: &str, style: &TextStyle, width: f32) -> TextLayout {
    let full = layout(fonts, text, style, None);
    if full.width <= width || full.width <= 0.0 {
        return full;
    }
    let ratio = width / full.width;
    layout(fonts, text, &TextStyle { size: style.size * ratio, line_height: style.line_height * ratio, ..style.clone() }, None)
}

pub(super) fn ellipsize(fonts: &Fonts, text: &str, style: &TextStyle, width: f32) -> TextLayout {
    let full = layout(fonts, text, style, None);
    if full.width <= width {
        return full;
    }
    let chars: Vec<char> = text.chars().collect();
    let (mut low, mut high) = (0, chars.len());
    while low < high {
        let mid = (low + high).div_ceil(2);
        let candidate: String = chars[..mid].iter().collect::<String>() + "…";
        if layout(fonts, &candidate, style, None).width <= width {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    layout(fonts, &(chars[..low].iter().collect::<String>() + "…"), style, None)
}
