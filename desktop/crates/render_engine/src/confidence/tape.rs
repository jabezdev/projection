use std::sync::Arc;

use crate::paint::{with_alpha, DrawList, Rect};
use crate::text::{layout, Fonts, TextAlign, TextStyle};

use super::layout::Layout;
use super::*;

pub(super) fn clock_text(h24: bool) -> String {
    chrono::Local::now().format(if h24 { "%H:%M" } else { "%-I:%M" }).to_string()
}

impl ConfidenceRenderer {
    pub(super) fn draw_topbar(&mut self, list: &mut DrawList, fonts: &Arc<Fonts>, laid: &Layout, m: &Metrics, tape: f32) {
        if !m.bar() {
            return;
        }
        list.fill(Rect::new(0.0, 0.0, m.w, m.topbar()), rgb(BAR));
        if m.clock {
            let text = clock_text(laid.style.clock_24h);
            if self.clock.as_ref().is_none_or(|(t, width, _)| *t != text || *width != m.w as u32) {
                let style = TextStyle { weight: 700, line_height: 5.4 * m.cq, align: TextAlign::Center, ..TextStyle::new(UI_FONT, 4.4 * m.cq) };
                self.clock = Some((text.clone(), m.w as u32, Arc::new(layout(fonts, &text, &style, Some(m.clock_width())))));
            }
            let (_, _, clock) = self.clock.as_ref().expect("clock laid out");
            list.text(clock, 0.0, ((m.topbar() - clock.height) / 2.0).round(), rgb("#ffffff"));
            list.fill(Rect::new(m.clock_width() - 1.0, 0.0, 1.0, m.topbar()), rgb(SEAM));
        }
        if m.tape {
            draw_tape(list, laid, m, tape, self.active);
        }
        list.fill(Rect::new(0.0, m.topbar() - 1.0, m.w, 1.0), rgb(SEAM));
    }
}

fn draw_tape(list: &mut DrawList, laid: &Layout, m: &Metrics, tape: f32, active: Option<(usize, usize)>) {
    let strip = Rect::new(m.tape_left(), 0.0, m.w - m.tape_left(), m.topbar());
    list.set_clip(Some(strip));
    let active_group = active.map(|(g, _)| g);
    let active_item = active_group.and_then(|g| laid.items.get(g).copied());
    let underline = 0.45 * m.cq;
    for card in &laid.cards {
        let rect = Rect::new(strip.x + card.x - tape, 0.0, card.width, m.topbar());
        if !rect.intersects(&strip) {
            continue;
        }
        let current = card.group.is_some() && card.group == active_group;
        let past = match (card.group, active_group) {
            (Some(g), Some(a)) => g < a,
            (None, _) => active_item.is_some_and(|a| card.item < a),
            _ => false,
        };
        let alpha = if past { 0.35 } else { 1.0 };
        let tone = if past { 0.2 } else { 1.0 };
        let color = with_alpha(saturate(card.color, tone), alpha);
        if card.group.is_none() && rect.x > strip.x {
            list.fill(Rect::new(rect.x, 0.0, 0.3 * m.cq, rect.h), rgb("#3a4550"));
        }
        let ink = if current {
            list.fill(Rect::new(rect.x, 0.0, rect.w - 1.0, rect.h), card.color);
            rgb(INK)
        } else if card.code {
            color
        } else if card.group.is_none() && active_item == Some(card.item) {
            rgb("#ffffff")
        } else {
            with_alpha(rgb("#a9b3bc"), alpha)
        };
        if card.group.is_some() && !current {
            list.fill(Rect::new(rect.x, rect.h - underline, rect.w - 1.0, underline), color);
        }
        list.fill(Rect::new(rect.right() - 1.0, 0.0, 1.0, rect.h), rgb(SEAM));
        let x = rect.x + (rect.w - card.text.width) / 2.0;
        list.text(&card.text, x.round(), ((rect.h - card.text.height) / 2.0).round(), ink);
    }
    list.set_clip(None);
}
