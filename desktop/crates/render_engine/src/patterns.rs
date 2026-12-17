use crate::paint::{DrawList, Rect};
use crate::scene::OverlayPattern;
use crate::text::{layout, Fonts, TextAlign, TextStyle};

pub(crate) fn draw_pattern(fonts: &Fonts, list: &mut DrawList, size: (u32, u32), pattern: &OverlayPattern) {
    let (w, h) = (size.0 as f32, size.1 as f32);
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    match pattern {
        OverlayPattern::None => {}
        OverlayPattern::White => {
            list.fill(Rect::new(0.0, 0.0, w, h), [1.0, 1.0, 1.0, 1.0]);
        }
        OverlayPattern::ColorBars => draw_color_bars(fonts, list, w, h, size),
        OverlayPattern::Grid { name } => draw_grid(fonts, list, w, h, size, name),
        OverlayPattern::SafeArea { name } => draw_safe_area(fonts, list, w, h, size, name),
        OverlayPattern::Identify { number, name, resolution } => draw_identify(fonts, list, w, h, *number, name, resolution),
    }
}

fn draw_color_bars(fonts: &Fonts, list: &mut DrawList, w: f32, h: f32, size: (u32, u32)) {
    const BARS: [[f32; 4]; 7] = [
        [0.75, 0.75, 0.75, 1.0],
        [0.75, 0.75, 0.0, 1.0],
        [0.0, 0.75, 0.75, 1.0],
        [0.0, 0.75, 0.0, 1.0],
        [0.75, 0.0, 0.75, 1.0],
        [0.75, 0.0, 0.0, 1.0],
        [0.0, 0.0, 0.75, 1.0],
    ];
    let top_h = h * 0.75;
    let bar_w = w / 7.0;
    for (i, color) in BARS.iter().enumerate() {
        list.fill(Rect::new(i as f32 * bar_w, 0.0, bar_w + 1.0, top_h), *color);
    }
    const LOWER: [[f32; 4]; 7] = [
        [0.0, 0.13, 0.30, 1.0],
        [1.0, 1.0, 1.0, 1.0],
        [0.20, 0.0, 0.42, 1.0],
        [0.04, 0.04, 0.04, 1.0],
        [0.08, 0.08, 0.08, 1.0],
        [0.14, 0.14, 0.14, 1.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    for (i, color) in LOWER.iter().enumerate() {
        list.fill(Rect::new(i as f32 * bar_w, top_h, bar_w + 1.0, h - top_h), *color);
    }
    let badge = Rect::new(w * 0.32, h * 0.42, w * 0.36, h * 0.16);
    list.fill(badge, [0.04, 0.04, 0.05, 0.85]);
    list.border(badge, (w * 0.002).max(2.0), [1.0, 1.0, 1.0, 0.8]);
    draw_centered_text(fonts, list, &format!("{} x {}", size.0, size.1), badge, (h * 0.055).max(16.0), [1.0; 4]);
}

fn draw_grid(fonts: &Fonts, list: &mut DrawList, w: f32, h: f32, size: (u32, u32), name: &str) {
    list.fill(Rect::new(0.0, 0.0, w, h), [0.07, 0.08, 0.10, 1.0]);
    let thin = (w.min(h) * 0.002).max(1.0);
    let bold = (thin * 2.0).max(2.0);
    let cols = 16;
    let rows = 9;
    for i in 0..=cols {
        let x = w * i as f32 / cols as f32;
        let color = if i == cols / 2 { [0.95, 0.65, 0.15, 0.9] } else { [0.30, 0.34, 0.40, 0.7] };
        let thickness = if i == cols / 2 { bold } else { thin };
        list.fill(Rect::new(x - thickness * 0.5, 0.0, thickness, h), color);
    }
    for j in 0..=rows {
        let y = h * j as f32 / rows as f32;
        let color = if j == rows / 2 { [0.95, 0.65, 0.15, 0.9] } else { [0.30, 0.34, 0.40, 0.7] };
        let thickness = if j == rows / 2 { bold } else { thin };
        list.fill(Rect::new(0.0, y - thickness * 0.5, w, thickness), color);
    }
    list.border(Rect::new(0.0, 0.0, w, h), bold * 1.5, [1.0, 1.0, 1.0, 0.9]);
    let box_rect = Rect::new(w * 0.25, h * 0.36, w * 0.50, h * 0.28);
    list.fill(box_rect, [0.05, 0.06, 0.08, 0.9]);
    list.border(box_rect, bold, [0.95, 0.65, 0.15, 0.9]);
    let label = format!("{name}\n{} x {}", size.0, size.1);
    draw_centered_text(fonts, list, &label, box_rect, (h * 0.055).max(16.0), [1.0; 4]);
}

fn draw_safe_area(fonts: &Fonts, list: &mut DrawList, w: f32, h: f32, size: (u32, u32), name: &str) {
    list.fill(Rect::new(0.0, 0.0, w, h), [0.05, 0.06, 0.08, 1.0]);
    let line = (w.min(h) * 0.003).max(2.0);
    list.border(Rect::new(0.0, 0.0, w, h), line, [0.9, 0.25, 0.25, 0.9]);
    let action = Rect::new(w * 0.05, h * 0.05, w * 0.90, h * 0.90);
    list.border(action, line, [0.2, 0.8, 0.95, 0.9]);
    let title = Rect::new(w * 0.10, h * 0.10, w * 0.80, h * 0.80);
    list.border(title, line, [0.95, 0.78, 0.2, 0.95]);
    let label = format!("{name} ({} x {})\nOuter: screen edge   Blue: 90% action safe   Yellow: 80% title safe", size.0, size.1);
    draw_centered_text(fonts, list, &label, title, (h * 0.04).max(14.0), [1.0; 4]);
}

fn draw_identify(fonts: &Fonts, list: &mut DrawList, w: f32, h: f32, number: u32, name: &str, resolution: &str) {
    let full = Rect::new(0.0, 0.0, w, h);
    list.fill(full, [0.05, 0.06, 0.09, 0.88]);
    let border = (w.min(h) * 0.012).max(4.0);
    list.border(Rect::new(border, border, (w - 2.0 * border).max(1.0), (h - 2.0 * border).max(1.0)), border * 0.5, [0.96, 0.68, 0.18, 1.0]);
    let num_size = (h * 0.38).clamp(36.0, 320.0);
    let num_rect = Rect::new(w * 0.1, h * 0.14, w * 0.8, h * 0.44);
    draw_centered_text(fonts, list, &number.to_string(), num_rect, num_size, [0.98, 0.78, 0.24, 1.0]);
    let sub_size = (h * 0.065).clamp(16.0, 64.0);
    let sub_rect = Rect::new(w * 0.1, h * 0.62, w * 0.8, h * 0.24);
    let caption = if resolution.is_empty() { name.to_string() } else { format!("{name}\n{resolution}") };
    draw_centered_text(fonts, list, &caption, sub_rect, sub_size, [1.0, 1.0, 1.0, 0.95]);
}

fn draw_centered_text(fonts: &Fonts, list: &mut DrawList, text: &str, rect: Rect, size: f32, color: [f32; 4]) {
    let style = TextStyle {
        weight: 800,
        line_height: size * 1.25,
        align: TextAlign::Center,
        ..TextStyle::new("Geist", size)
    };
    let laid = std::sync::Arc::new(layout(fonts, text, &style, Some(rect.w.max(1.0))));
    let y = rect.y + (rect.h - laid.height) * 0.5;
    list.text(&laid, rect.x, y, color);
}
