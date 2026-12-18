use std::sync::Arc;
use std::time::Instant;

use crate::paint::{with_alpha, DrawList, Rect};
use crate::scene::{AnnouncementLayer, AnnouncementMode};
use crate::text::{layout, Fonts, TextAlign, TextStyle};

use super::media_stage::MediaStage;

const UI_FONT: &str = "Geist";

pub(super) fn draw_announcement(
    media: &mut MediaStage,
    list: &mut DrawList,
    fonts: &Arc<Fonts>,
    size: (u32, u32),
    announcement: &AnnouncementLayer,
    now: Instant,
    fade_ms: f32,
) {
    media.update(now, fade_ms);
    let (w, h) = (size.0 as f32, size.1 as f32);
    let cq = w / 100.0;
    match announcement.mode {
        AnnouncementMode::Fullscreen => {
            let full = Rect::new(0.0, 0.0, w, h);
            list.fill(full, announcement.background);
            if announcement.image.is_some() {
                media.draw(list, full, now);
            }
            let has_text = !announcement.title.trim().is_empty() || !announcement.body.trim().is_empty();
            if has_text {
                let scrim = if announcement.image.is_some() { [0.05, 0.06, 0.08, 0.72] } else { [0.0; 4] };
                let pad_x = 8.0 * cq;
                let max_w = (w - 2.0 * pad_x).max(64.0);
                let title_style = TextStyle { weight: 800, line_height: 5.6 * cq, align: TextAlign::Left, ..TextStyle::new(UI_FONT, 4.6 * cq) };
                let body_style = TextStyle { weight: 500, line_height: 4.1 * cq, align: TextAlign::Left, ..TextStyle::new(UI_FONT, 2.9 * cq) };
                let title_laid = (!announcement.title.trim().is_empty()).then(|| Arc::new(layout(fonts, announcement.title.trim(), &title_style, Some(max_w))));
                let body_laid = (!announcement.body.trim().is_empty()).then(|| Arc::new(layout(fonts, announcement.body.trim(), &body_style, Some(max_w))));
                let gap = if title_laid.is_some() && body_laid.is_some() { 1.6 * cq } else { 0.0 };
                let total_h = title_laid.as_ref().map_or(0.0, |l| l.height) + body_laid.as_ref().map_or(0.0, |l| l.height) + gap;
                let box_pad_y = 3.0 * cq;
                let top = if announcement.image.is_some() { h - total_h - box_pad_y * 2.0 - 4.0 * cq } else { (h - total_h) / 2.0 - box_pad_y };
                let card = Rect::new(pad_x - 2.0 * cq, top.max(2.0 * cq), max_w + 4.0 * cq, total_h + box_pad_y * 2.0);
                list.fill(card, scrim);
                list.fill(Rect::new(card.x, card.y, 0.55 * cq, card.h), announcement.accent);
                let mut y = card.y + box_pad_y;
                if let Some(title) = title_laid {
                    list.text(&title, pad_x, y, announcement.color);
                    y += title.height + gap;
                }
                if let Some(body) = body_laid {
                    list.text(&body, pad_x, y, with_alpha(announcement.color, 0.9));
                }
            }
            if announcement.slide_count > 1 {
                let badge = format!("{} / {}", announcement.slide_index + 1, announcement.slide_count);
                let style = TextStyle { weight: 700, line_height: 2.2 * cq, align: TextAlign::Right, ..TextStyle::new(UI_FONT, 1.8 * cq) };
                let laid = Arc::new(layout(fonts, &badge, &style, None));
                let pill = Rect::new(w - laid.width - 4.5 * cq, h - laid.height - 3.0 * cq, laid.width + 2.2 * cq, laid.height + 1.1 * cq);
                list.fill(pill, [0.05, 0.06, 0.08, 0.72]);
                list.text(&laid, pill.x + 1.1 * cq, pill.y + 0.55 * cq, with_alpha(announcement.color, 0.85));
            }
        }
        AnnouncementMode::Banner => {
            let bar_h = (h * 0.12).clamp(48.0, 140.0);
            let rect = Rect::new(0.0, h - bar_h, w, bar_h);
            list.fill(rect, announcement.background);
            list.fill(Rect::new(0.0, rect.y, w, (0.3 * cq).max(2.0)), announcement.accent);
            let combined = match (announcement.title.trim(), announcement.body.trim()) {
                ("", b) => b.to_string(),
                (t, "") => t.to_string(),
                (t, b) => format!("{t}: {b}"),
            };
            if !combined.is_empty() {
                let style = TextStyle { weight: 700, line_height: 3.4 * cq, align: TextAlign::Left, ..TextStyle::new(UI_FONT, 2.5 * cq) };
                let laid = Arc::new(layout(fonts, &combined, &style, Some((w - 6.0 * cq).max(64.0))));
                list.set_clip(Some(rect));
                list.text(&laid, 3.0 * cq, rect.y + (rect.h - laid.height) / 2.0, announcement.color);
                list.set_clip(None);
            }
        }
        AnnouncementMode::CornerCard => {
            let card_w = (w * 0.34).clamp(240.0, 680.0);
            let pad = 1.8 * cq;
            let inner_w = (card_w - 2.0 * pad).max(64.0);
            let title_style = TextStyle { weight: 800, line_height: 2.8 * cq, align: TextAlign::Left, ..TextStyle::new(UI_FONT, 2.3 * cq) };
            let body_style = TextStyle { weight: 500, line_height: 2.4 * cq, align: TextAlign::Left, ..TextStyle::new(UI_FONT, 1.85 * cq) };
            let title_laid = (!announcement.title.trim().is_empty()).then(|| Arc::new(layout(fonts, announcement.title.trim(), &title_style, Some(inner_w))));
            let body_laid = (!announcement.body.trim().is_empty()).then(|| Arc::new(layout(fonts, announcement.body.trim(), &body_style, Some(inner_w))));
            let gap = if title_laid.is_some() && body_laid.is_some() { 0.8 * cq } else { 0.0 };
            let card_h = (pad * 2.0 + title_laid.as_ref().map_or(0.0, |l| l.height) + body_laid.as_ref().map_or(0.0, |l| l.height) + gap).max(48.0);
            let rect = Rect::new(w - card_w - 2.5 * cq, h - card_h - 3.0 * cq, card_w, card_h);
            list.fill(rect, announcement.background);
            list.fill(Rect::new(rect.x, rect.y, (0.4 * cq).max(3.0), rect.h), announcement.accent);
            let mut y = rect.y + pad;
            if let Some(title) = title_laid {
                list.text(&title, rect.x + pad, y, announcement.color);
                y += title.height + gap;
            }
            if let Some(body) = body_laid {
                list.text(&body, rect.x + pad, y, with_alpha(announcement.color, 0.88));
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_ticker_strip(
    list: &mut DrawList,
    fonts: &Arc<Fonts>,
    rect: Rect,
    text: &str,
    font_px: f32,
    background: [f32; 4],
    color: [f32; 4],
    accent: [f32; 4],
    speed_px: f32,
    started_at_ms: i64,
    now_ms: i64,
) {
    list.fill(rect, background);
    let stripe = (font_px * 0.12).max(2.0);
    list.fill(Rect::new(rect.x, rect.y, rect.w, stripe), accent);
    let style = TextStyle { weight: 800, line_height: font_px * 1.2, align: TextAlign::Left, ..TextStyle::new(UI_FONT, font_px) };
    let laid = Arc::new(layout(fonts, text, &style, None));
    let elapsed_s = ((now_ms - started_at_ms).max(0) as f32) / 1000.0;
    let gap = (rect.w * 0.25).max(120.0);
    let period = rect.w + laid.width + gap;
    let travel = (elapsed_s * speed_px.max(20.0)) % period;
    let x = rect.x + rect.w - travel;
    let y = rect.y + (rect.h - laid.height) / 2.0;
    list.set_clip(Some(rect));
    list.text(&laid, x, y, color);
    if x + laid.width + gap < rect.right() {
        list.text(&laid, x + period, y, color);
    }
    list.set_clip(None);
}
