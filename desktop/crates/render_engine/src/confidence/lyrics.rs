use crate::paint::{DrawList, Rect};

use super::layout::Layout;
use super::*;

pub(super) fn draw_lyrics(list: &mut DrawList, laid: &Layout, m: &Metrics, scroll: f32, active: Option<(usize, usize)>) {
    let viewport = Rect::new(0.0, m.scroll_top(), m.w, m.scroll_height());
    list.set_clip(Some(viewport));
    if let Some(waiting) = &laid.waiting {
        list.text(waiting, 0.0, viewport.y + (viewport.h - waiting.height) / 2.0, rgb(UPCOMING));
    }
    let origin = m.scroll_top() - scroll;
    let active_group = active.map(|(g, _)| g);
    let active_item = active_group.and_then(|g| laid.items.get(g).copied());
    let pad = m.cq;
    for (index, section) in laid.sections.iter().enumerate() {
        let rect = Rect::new(0.0, origin + section.top, m.aside(), section.height);
        if !rect.intersects(&viewport) {
            continue;
        }
        let current = active_group == Some(index);
        let done = active_group.is_some_and(|g| index < g);
        let tint = if current { 0.42 } else if done { 0.12 } else { 0.22 };
        list.fill(rect, mix(section.color, tint, rgb(BACKGROUND)));
        let label = &section.label;
        let y = if label.height + 2.0 * pad > rect.h {
            rect.y + (rect.h - label.height) / 2.0
        } else {
            (viewport.y + pad).max(rect.y + pad).min(rect.bottom() - label.height - pad)
        };
        let color = if current { rgb("#ffffff") } else if done { mix(section.color, 0.5, rgb(BACKGROUND)) } else { section.color };
        list.text(label, ((m.aside() - label.width) / 2.0).round(), y.round(), color);
    }
    for header in &laid.headers {
        let top = origin + header.top;
        if top > viewport.bottom() || top + m.header() < viewport.y {
            continue;
        }
        if header.top > m.lead() {
            list.fill(Rect::new(0.0, top, m.w, 1.0), rgb(SEAM));
        }
        let ink = match active_item {
            Some(item) if item == header.item => rgb("#e8edf1"),
            Some(item) if header.item < item => rgb(PAST),
            _ => rgb(UPCOMING),
        };
        list.text(&header.title, m.text_x(), (top + m.header() - header.title.height - 1.2 * m.cq).round(), ink);
    }
    let active_row = active.and_then(|(g, l)| laid.rows.iter().position(|r| r.group == g && r.line == l));
    for (index, row) in laid.rows.iter().enumerate() {
        let rect = Rect::new(m.aside(), origin + row.top, m.w - m.aside(), row.height);
        if !rect.intersects(&viewport) {
            continue;
        }
        let (color, chord_color, note_color) = match active_row {
            Some(a) if index == a => {
                list.fill(rect, rgb(ACTIVE_FILL));
                list.fill(Rect::new(rect.x, rect.y, m.marker(), rect.h), laid.sections[row.group].color);
                (rgb("#ffffff"), rgb(CHORD), rgb(NOTE))
            }
            Some(a) if index == a + 1 => (rgb(NEXT), mix(rgb(CHORD), 0.78, rgb(BACKGROUND)), mix(rgb(NOTE), 0.78, rgb(BACKGROUND))),
            Some(a) if index < a => (rgb(PAST), mix(rgb(CHORD), 0.3, rgb(BACKGROUND)), mix(rgb(NOTE), 0.3, rgb(BACKGROUND))),
            _ => (rgb(UPCOMING), mix(rgb(CHORD), 0.55, rgb(BACKGROUND)), mix(rgb(NOTE), 0.55, rgb(BACKGROUND))),
        };
        let base_y = rect.y + m.row_pad();
        if let Some(note) = &row.note {
            list.text(note, m.text_x(), base_y, note_color);
        }
        if !row.lines.is_empty() {
            for chord in &row.chords {
                list.text(&chord.text, (m.text_x() + chord.x).round(), base_y + chord.y, chord_color);
            }
            for row_line in &row.lines {
                let line_color = if row_line.secondary { mix(color, 0.72, rgb(BACKGROUND)) } else { color };
                list.text(&row_line.text, m.text_x(), base_y + row_line.y, line_color);
            }
        } else {
            list.text(&row.text, m.text_x(), base_y + row.text_y, color);
        }
    }
    list.set_clip(None);
}
