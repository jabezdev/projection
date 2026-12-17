use std::sync::Arc;
use std::time::Instant;

use crate::paint::{DrawList, Rect};
use crate::scene::StageClock;
use crate::text::{layout, Fonts, TextLayout, TextStyle};

use super::*;

const MARQUEE_HOLD_S: f32 = 1.5;

pub(super) struct StageText {
    key: String,
    width: u32,
    laid: Arc<TextLayout>,
    since: Instant,
    pub(super) scrolls: bool,
}

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

pub(super) fn timer_text(clock: &StageClock) -> String {
    format_ms(clock.remaining(now_ms()))
}

pub(super) fn format_ms(ms: i64) -> String {
    let over = ms < 0;
    let seconds = if over { (-ms + 999) / 1000 } else { (ms + 999) / 1000 };
    let (h, m, s) = (seconds / 3600, (seconds / 60) % 60, seconds % 60);
    let sign = if over { "+" } else { "" };
    if h > 0 { format!("{sign}{h}:{m:02}:{s:02}") } else { format!("{sign}{m}:{s:02}") }
}

pub(super) fn marquee_offset(elapsed_s: f32, speed: f32, period: f32) -> f32 {
    if period <= 0.0 { 0.0 } else { ((elapsed_s - MARQUEE_HOLD_S).max(0.0) * speed) % period }
}

impl ConfidenceRenderer {
    pub(super) fn draw_stage(&mut self, list: &mut DrawList, fonts: &Arc<Fonts>, m: &Metrics, size: (u32, u32), now: Instant) {
        let stage = self.scene.stage.clone();
        if stage.is_empty() {
            return;
        }
        let top = m.footer_top();
        list.fill(Rect::new(0.0, top, m.w, m.footer), rgb(BAR));
        let mut timer_w = 0.0;
        if let Some(clock) = stage.timer {
            let remaining = clock.remaining(now_ms());
            let text = format_ms(remaining);
            if self.timer.as_ref().is_none_or(|(t, w, _)| *t != text || *w != size.0) {
                let style = TextStyle { weight: 800, line_height: 8.0 * m.cq, ..TextStyle::new(UI_FONT, 7.2 * m.cq) };
                self.timer = Some((text.clone(), size.0, Arc::new(layout(fonts, &text, &style, None))));
            }
            let warn = self.scene.style.timer_warn_ms;
            let (background, color, caption) = if clock.up {
                if clock.ends_at_ms.is_some() { (rgb(BAR), rgb("#ffffff"), ("Elapsed", rgb(UPCOMING))) } else { (rgb(BAR), rgb(UPCOMING), ("Paused", rgb(UPCOMING))) }
            } else if remaining <= 0 {
                (rgb(OVER), rgb("#ffffff"), ("Over time", rgb(OVER)))
            } else if remaining <= warn {
                (rgb(WARN), rgb(INK), ("Wrap up", rgb(WARN)))
            } else if clock.ends_at_ms.is_some() {
                (rgb(BAR), rgb("#ffffff"), (if clock.to_time { "Starts in" } else { "Time left" }, rgb(UPCOMING)))
            } else {
                (rgb(BAR), rgb(UPCOMING), ("Paused", rgb(UPCOMING)))
            };
            let (_, _, laid) = self.timer.as_ref().expect("timer laid out");
            timer_w = m.timer_width(laid.width);
            let rect = Rect::new(m.w - timer_w, top, timer_w, m.footer);
            list.fill(rect, background);
            list.fill(Rect::new(rect.x, top, 1.0, m.footer), rgb(SEAM));
            list.set_clip(Some(rect));
            list.text(laid, (rect.x + (rect.w - laid.width) / 2.0).round(), (rect.y + (rect.h - laid.height) / 2.0).round(), color);
            list.set_clip(None);
            if stage.message.is_empty() {
                let style = TextStyle { weight: 800, line_height: 5.4 * m.cq, ..TextStyle::new(UI_FONT, 4.6 * m.cq) };
                let label = Arc::new(layout(fonts, caption.0, &style, None));
                list.text(&label, 3.0 * m.cq, (top + (m.footer - label.height) / 2.0).round(), caption.1);
            }
        } else {
            self.timer = None;
        }
        list.fill(Rect::new(0.0, top, m.w - timer_w, 1.0), rgb(SEAM));
        if stage.message.is_empty() {
            self.message = None;
            return;
        }
        if self.message.as_ref().is_none_or(|t| t.key != stage.message || t.width != size.0) {
            let style = TextStyle { weight: 800, line_height: 5.4 * m.cq, ..TextStyle::new(UI_FONT, 4.6 * m.cq) };
            let text = stage.message.split_whitespace().collect::<Vec<_>>().join(" ");
            let since = self.message.as_ref().filter(|t| t.key == stage.message).map_or(now, |t| t.since);
            self.message = Some(StageText { key: stage.message.clone(), width: size.0, laid: Arc::new(layout(fonts, &text, &style, None)), since, scrolls: false });
        }
        let rect = Rect::new(0.0, top, m.w - timer_w, m.footer);
        list.fill(rect, rgb("#ffd23f"));
        let message = self.message.as_mut().expect("message laid out");
        let inset = 3.0 * m.cq;
        let y = rect.y + (rect.h - message.laid.height) / 2.0;
        let ink = rgb(INK);
        message.scrolls = message.laid.width > rect.w - 2.0 * inset;
        list.set_clip(Some(rect));
        if message.scrolls {
            let period = message.laid.width + 8.0 * m.cq;
            let x = inset - marquee_offset(now.duration_since(message.since).as_secs_f32(), 6.0 * m.cq, period);
            list.text(&message.laid, x, y, ink);
            list.text(&message.laid, x + period, y, ink);
        } else {
            list.text(&message.laid, inset, y, ink);
        }
        list.set_clip(None);
    }
}

#[cfg(test)]
mod tests {
    use super::{format_ms, marquee_offset};

    #[test]
    fn timers_count_down_then_show_overtime() {
        assert_eq!(format_ms(30 * 60_000), "30:00");
        assert_eq!(format_ms(61_500), "1:02");
        assert_eq!(format_ms(0), "0:00");
        assert_eq!(format_ms(-1_000), "+0:01");
        assert_eq!(format_ms(-65_000), "+1:05");
        assert_eq!(format_ms(3_600_000 + 5_000), "1:00:05");
    }

    #[test]
    fn long_messages_hold_then_loop() {
        assert_eq!(marquee_offset(1.0, 100.0, 500.0), 0.0);
        assert_eq!(marquee_offset(2.5, 100.0, 500.0), 100.0);
        assert_eq!(marquee_offset(7.5, 100.0, 500.0), 100.0);
    }
}
