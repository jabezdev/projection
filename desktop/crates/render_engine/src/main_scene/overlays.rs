use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use crate::media::MediaTextures;
use crate::paint::{with_alpha, DrawList, Rect};
use crate::scene::{
    Activity, AnnouncementLayer, AudienceMessageLayer, AudienceMessagePosition, AudienceMessageStyle, Fit,
    MediaLayer, MediaSource, OverlayAnchor, PropLayer, PropLayerKind,
};
use crate::text::{layout, Fonts, TextAlign, TextStyle};

use super::announcement_draw::{draw_announcement as render_announcement, draw_ticker_strip};
use super::media_stage::{Handle, MediaStage};

const UI_FONT: &str = "Geist";

#[derive(Default)]
pub(super) struct OverlayRenderer {
    announcement_media: MediaStage,
    prop_images: HashMap<String, (MediaSource, Handle)>,
    last_dynamic_text: HashMap<String, String>,
}

fn wall_now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

pub(super) fn clock_string(format_24h: bool, show_seconds: bool) -> String {
    let fmt = match (format_24h, show_seconds) {
        (true, true) => "%H:%M:%S",
        (true, false) => "%H:%M",
        (false, true) => "%-I:%M:%S %p",
        (false, false) => "%-I:%M %p",
    };
    chrono::Local::now().format(fmt).to_string()
}

pub(super) fn format_countdown(ms: i64) -> String {
    let over = ms < 0;
    let secs = if over { (-ms + 999) / 1000 } else { (ms + 999) / 1000 };
    let (h, m, s) = (secs / 3600, (secs / 60) % 60, secs % 60);
    let sign = if over { "+" } else { "" };
    if h > 0 { format!("{sign}{h}:{m:02}:{s:02}") } else { format!("{sign}{m}:{s:02}") }
}

fn prop_dynamic_text(prop: &PropLayer, now_ms: i64) -> Option<String> {
    match &prop.kind {
        PropLayerKind::Clock { format_24h, show_seconds, label } => {
            let value = clock_string(*format_24h, *show_seconds);
            Some(if label.trim().is_empty() { value } else { format!("{}  {value}", label.trim()) })
        }
        PropLayerKind::Countdown { label, remaining_ms, ends_at_ms } => {
            let rem = match ends_at_ms {
                Some(end) => end - now_ms,
                None => *remaining_ms,
            };
            let value = format_countdown(rem);
            Some(if label.trim().is_empty() { value } else { format!("{}  {value}", label.trim()) })
        }
        _ => None,
    }
}

fn anchor_rect(anchor: OverlayAnchor, w: f32, h: f32, box_w: f32, box_h: f32, mx: f32, my: f32) -> Rect {
    let x = match anchor {
        OverlayAnchor::TopLeft | OverlayAnchor::BottomLeft => mx,
        OverlayAnchor::TopCenter | OverlayAnchor::Center | OverlayAnchor::BottomCenter => (w - box_w) / 2.0,
        OverlayAnchor::TopRight | OverlayAnchor::BottomRight => (w - mx - box_w).max(0.0),
    };
    let y = match anchor {
        OverlayAnchor::TopLeft | OverlayAnchor::TopCenter | OverlayAnchor::TopRight => my,
        OverlayAnchor::Center => (h - box_h) / 2.0,
        OverlayAnchor::BottomLeft | OverlayAnchor::BottomCenter | OverlayAnchor::BottomRight => (h - my - box_h).max(0.0),
    };
    Rect::new(x, y, box_w, box_h)
}

impl OverlayRenderer {
    pub(super) fn set_scene(
        &mut self,
        announcement: Option<&AnnouncementLayer>,
        props: &[PropLayer],
        media: &MediaTextures,
        now: Instant,
        fade_ms: f32,
    ) {
        let ann_layer = announcement.and_then(|a| a.image.clone()).map(|source| MediaLayer { source, fit: Fit::Cover });
        self.announcement_media.set(ann_layer.as_ref(), media, now, fade_ms);

        let mut next_images = HashMap::new();
        for prop in props {
            if let PropLayerKind::Image { source, .. } = &prop.kind {
                if let Some((existing_src, handle)) = self.prop_images.remove(&prop.id) {
                    if &existing_src == source {
                        next_images.insert(prop.id.clone(), (existing_src, handle));
                        continue;
                    }
                }
                next_images.insert(prop.id.clone(), (source.clone(), Handle::open(source, media)));
            }
        }
        self.prop_images = next_images;
        self.last_dynamic_text.retain(|id, _| props.iter().any(|p| &p.id == id));
    }

    pub(super) fn activity(&self, props: &[PropLayer], message: Option<&AudienceMessageLayer>, now: Instant) -> Activity {
        let now_ms = wall_now_ms();
        let ticker_msg = message.is_some_and(|m| m.style == AudienceMessageStyle::Ticker);
        let ticker_prop = props.iter().any(|p| matches!(p.kind, PropLayerKind::Ticker { .. }));
        let dynamic_changed = props.iter().any(|p| {
            prop_dynamic_text(p, now_ms).is_some_and(|text| self.last_dynamic_text.get(&p.id) != Some(&text))
        });
        let images_pending = self.prop_images.values().any(|(_, h)| !h.ready());
        let image_gen: u64 = self.prop_images.values().map(|(_, h)| h.generation()).sum();
        let image_video = self.prop_images.values().any(|(s, _)| matches!(s, MediaSource::Video(_)));

        let own = Activity {
            redraw: ticker_msg || ticker_prop || dynamic_changed || images_pending || image_video,
            settled: !images_pending,
            generation: image_gen,
            loading: images_pending,
        };
        self.announcement_media.activity(now).and(own)
    }

    pub(super) fn draw_announcement(
        &mut self,
        list: &mut DrawList,
        fonts: &Arc<Fonts>,
        size: (u32, u32),
        announcement: &AnnouncementLayer,
        now: Instant,
        fade_ms: f32,
    ) {
        render_announcement(&mut self.announcement_media, list, fonts, size, announcement, now, fade_ms);
    }

    pub(super) fn draw_props(&mut self, list: &mut DrawList, fonts: &Arc<Fonts>, size: (u32, u32), props: &[PropLayer]) {
        let (w, h) = (size.0 as f32, size.1 as f32);
        let cq = w / 100.0;
        let now_ms = wall_now_ms();
        for prop in props {
            let mx = prop.margin_x * w;
            let my = prop.margin_y * h;
            match &prop.kind {
                PropLayerKind::Image { scale, opacity, .. } => {
                    if let Some((_, handle)) = self.prop_images.get(&prop.id) {
                        let box_w = (w * scale.clamp(0.04, 1.0)).max(24.0);
                        let box_h = (h * scale.clamp(0.04, 1.0)).max(24.0);
                        let rect = anchor_rect(prop.anchor, w, h, box_w, box_h, mx, my);
                        handle.draw(list, rect, Fit::Contain, opacity.clamp(0.05, 1.0));
                    }
                }
                PropLayerKind::Clock { .. } | PropLayerKind::Countdown { .. } => {
                    let Some(text) = prop_dynamic_text(prop, now_ms) else { continue };
                    self.last_dynamic_text.insert(prop.id.clone(), text.clone());
                    draw_text_pill(list, fonts, size, prop, &text, "");
                }
                PropLayerKind::TextBanner { text, subtext } => {
                    if text.trim().is_empty() && subtext.trim().is_empty() {
                        continue;
                    }
                    draw_text_pill(list, fonts, size, prop, text.trim(), subtext.trim());
                }
                PropLayerKind::Ticker { text, speed, started_at_ms } => {
                    let clean = text.split_whitespace().collect::<Vec<_>>().join(" ");
                    if clean.is_empty() {
                        continue;
                    }
                    let font_px = (prop.font_size_pct * cq).max(12.0);
                    let bar_h = (font_px * 2.1).clamp(32.0, h * 0.2);
                    let top = matches!(prop.anchor, OverlayAnchor::TopLeft | OverlayAnchor::TopCenter | OverlayAnchor::TopRight);
                    let rect = Rect::new(0.0, if top { my } else { h - my - bar_h }, w, bar_h);
                    draw_ticker_strip(list, fonts, rect, &clean, font_px, prop.background, prop.color, prop.accent, *speed * (w / 1920.0), *started_at_ms, now_ms);
                }
            }
        }
    }

    pub(super) fn draw_audience_message(&self, list: &mut DrawList, fonts: &Arc<Fonts>, size: (u32, u32), msg: &AudienceMessageLayer) {
        let clean = msg.text.split_whitespace().collect::<Vec<_>>().join(" ");
        if clean.is_empty() {
            return;
        }
        let (w, h) = (size.0 as f32, size.1 as f32);
        let cq = w / 100.0;
        let now_ms = wall_now_ms();
        match msg.style {
            AudienceMessageStyle::Banner => {
                let font_px = (2.8 * cq).max(14.0);
                let style = TextStyle { weight: 800, line_height: font_px * 1.25, align: TextAlign::Center, ..TextStyle::new(UI_FONT, font_px) };
                let laid = Arc::new(layout(fonts, &clean, &style, Some((w - 8.0 * cq).max(64.0))));
                let bar_h = (laid.height + 2.4 * cq).max(42.0);
                let y = match msg.position {
                    AudienceMessagePosition::Bottom | AudienceMessagePosition::BottomLeft | AudienceMessagePosition::BottomRight => h - bar_h,
                    _ => 0.0,
                };
                let rect = Rect::new(0.0, y, w, bar_h);
                list.fill(rect, msg.background);
                let accent_h = (0.35 * cq).max(3.0);
                let accent_y = if y > 0.0 { rect.y } else { rect.bottom() - accent_h };
                list.fill(Rect::new(0.0, accent_y, w, accent_h), msg.accent);
                list.text(&laid, 4.0 * cq, rect.y + (rect.h - laid.height) / 2.0, msg.color);
            }
            AudienceMessageStyle::Ticker => {
                let font_px = (2.7 * cq).max(14.0);
                let bar_h = (font_px * 2.15).clamp(40.0, h * 0.16);
                let y = match msg.position {
                    AudienceMessagePosition::Bottom | AudienceMessagePosition::BottomLeft | AudienceMessagePosition::BottomRight => h - bar_h,
                    _ => 0.0,
                };
                let rect = Rect::new(0.0, y, w, bar_h);
                draw_ticker_strip(list, fonts, rect, &clean, font_px, msg.background, msg.color, msg.accent, msg.ticker_speed * (w / 1920.0), msg.started_at_ms, now_ms);
            }
            AudienceMessageStyle::Corner => {
                let font_px = (2.4 * cq).max(13.0);
                let pad_x = 1.8 * cq;
                let pad_y = 1.2 * cq;
                let max_w = (w * 0.44).max(180.0);
                let style = TextStyle { weight: 800, line_height: font_px * 1.25, align: TextAlign::Left, ..TextStyle::new(UI_FONT, font_px) };
                let laid = Arc::new(layout(fonts, &clean, &style, Some(max_w)));
                let box_w = (laid.width + pad_x * 2.0 + 0.5 * cq).min(w - 4.0 * cq);
                let box_h = laid.height + pad_y * 2.0;
                let anchor = match msg.position {
                    AudienceMessagePosition::TopLeft => OverlayAnchor::TopLeft,
                    AudienceMessagePosition::TopRight | AudienceMessagePosition::Top => OverlayAnchor::TopRight,
                    AudienceMessagePosition::BottomLeft => OverlayAnchor::BottomLeft,
                    AudienceMessagePosition::BottomRight | AudienceMessagePosition::Bottom => OverlayAnchor::BottomRight,
                };
                let rect = anchor_rect(anchor, w, h, box_w, box_h, 2.5 * cq, 3.0 * cq);
                list.fill(rect, msg.background);
                list.fill(Rect::new(rect.x, rect.y, (0.45 * cq).max(4.0), rect.h), msg.accent);
                list.text(&laid, rect.x + pad_x + 0.3 * cq, rect.y + pad_y, msg.color);
            }
        }
    }
}

fn draw_text_pill(list: &mut DrawList, fonts: &Arc<Fonts>, size: (u32, u32), prop: &PropLayer, primary: &str, secondary: &str) {
    let (w, h) = (size.0 as f32, size.1 as f32);
    let cq = w / 100.0;
    let font_px = (prop.font_size_pct * cq).max(12.0);
    let pad_x = 1.6 * cq;
    let pad_y = 1.0 * cq;
    let max_w = (w * 0.65).max(140.0);
    let p_style = TextStyle { weight: 800, line_height: font_px * 1.2, align: TextAlign::Left, ..TextStyle::new(UI_FONT, font_px) };
    let s_style = TextStyle { weight: 500, line_height: font_px * 0.95, align: TextAlign::Left, ..TextStyle::new(UI_FONT, font_px * 0.72) };
    let p_laid = (!primary.is_empty()).then(|| Arc::new(layout(fonts, primary, &p_style, Some(max_w))));
    let s_laid = (!secondary.is_empty()).then(|| Arc::new(layout(fonts, secondary, &s_style, Some(max_w))));
    let content_w = p_laid.as_ref().map_or(0.0, |l| l.width).max(s_laid.as_ref().map_or(0.0, |l| l.width));
    let gap = if p_laid.is_some() && s_laid.is_some() { 0.4 * cq } else { 0.0 };
    let content_h = p_laid.as_ref().map_or(0.0, |l| l.height) + s_laid.as_ref().map_or(0.0, |l| l.height) + gap;
    let accent_w = (0.35 * cq).max(3.0);
    let rect = anchor_rect(prop.anchor, w, h, content_w + pad_x * 2.0 + accent_w, content_h + pad_y * 2.0, prop.margin_x * w, prop.margin_y * h);
    list.fill(rect, prop.background);
    list.fill(Rect::new(rect.x, rect.y, accent_w, rect.h), prop.accent);
    let mut y = rect.y + pad_y;
    if let Some(laid) = p_laid {
        list.text(&laid, rect.x + accent_w + pad_x, y, prop.color);
        y += laid.height + gap;
    }
    if let Some(laid) = s_laid {
        list.text(&laid, rect.x + accent_w + pad_x, y, with_alpha(prop.color, 0.85));
    }
}
