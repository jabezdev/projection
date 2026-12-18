use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use crate::media::MediaTextures;
use crate::paint::{with_alpha, DrawList, Placement, Rect, Reveal};
use crate::scene::{Activity, Display, LyricStyle, MainScene, MediaLayer, TransitionKind};
use crate::text::{layout, Fonts, TextAlign, TextLayout, TextStyle};

use super::fit::{fit, Fitted, SlideText};
use super::motion::{flush, now_ms, MotionContext, MotionStage};
use crate::paint::Painter;
use crate::Gpu;

use super::*;

pub struct MainRenderer {
    pub(super) scene: MainScene,
    pub(super) background: MediaStage,
    pub(super) logo: MediaStage,
    pub(super) lyrics: Lyrics,
    pub(super) layouts: HashMap<SlideText, Arc<Fitted>>,
    pub(super) layout_key: Option<(LyricGeometry, bool)>,
    pub(super) logo_text: Option<(u32, Arc<TextLayout>)>,
    pub(super) motion: MotionStage,
    pub(super) overlay: Option<DrawList>,
}

impl Default for MainRenderer {
    fn default() -> Self {
        Self {
            scene: MainScene { transition_ms: 250.0, ..Default::default() },
            background: MediaStage::default(),
            logo: MediaStage::default(),
            lyrics: Lyrics::default(),
            layouts: HashMap::new(),
            layout_key: None,
            logo_text: None,
            motion: MotionStage::default(),
            overlay: None,
        }
    }
}

impl MainRenderer {
    pub fn set_scene(&mut self, scene: MainScene, media: &MediaTextures, now: Instant) {
        let fade = scene.transition_ms;
        self.background.set_transition(scene.transition);
        self.background.set(scene.background.as_ref(), media, now, fade);
        if scene.display == Display::Logo {
            let logo = scene.logo.clone().map(|source| MediaLayer { source, fit: crate::scene::Fit::Contain });
            self.logo.set(logo.as_ref(), media, now, fade);
        } else {
            self.logo.clear();
        }
        let slide = if scene.display == Display::Live {
            SlideText { text: scene.text.clone(), parallel: scene.parallel.clone(), caption: scene.caption.clone() }
        } else {
            SlideText::default()
        };
        self.lyrics.set(&slide, now, fade, scene.transition);
        self.motion.set(scene.motion.iter().chain(&scene.layered).cloned().collect());
        self.scene = scene;
    }

    pub fn activity(&self, now: Instant) -> Activity {
        let reveal_ms = self.scene.style.text_in.map_or(0.0, |t| t.ms);
        let lyrics = self.lyrics.running(now, reveal_ms);
        self.background
            .activity(now)
            .and(self.logo.activity(now))
            .and(Activity { redraw: lyrics, settled: !lyrics, generation: 0, loading: false })
            .and(self.motion.activity(now_ms()))
    }

    pub fn frame(&mut self, fonts: &Arc<Fonts>, size: (u32, u32), now: Instant) -> DrawList {
        let fade = self.scene.transition_ms;
        self.background.update(now, fade);
        self.logo.update(now, fade);
        self.lyrics.update(now);
        let (w, h) = (size.0 as f32, size.1 as f32);
        let full = Rect::new(0.0, 0.0, w, h);
        let mut list = DrawList::new();
        self.background.draw(&mut list, full, now);
        if matches!(self.scene.display, Display::Black | Display::Logo) {
            list.fill(full, [0.0, 0.0, 0.0, 1.0]);
        }

        let style = self.scene.style.clone();
        let geometry = LyricGeometry::new(&style, size);
        let key = (geometry.clone(), style.caps);
        if self.layout_key.as_ref() != Some(&key) {
            self.layouts.clear();
            self.layout_key = Some(key);
        }
        let mut top = DrawList::new();
        let motion = self.motion.active();
        self.draw_lyrics(fonts, if motion { &mut top } else { &mut list }, &geometry, &style, now);
        if motion {
            self.draw_logo(fonts, &mut top, &geometry, size, now);
            self.overlay = Some(top);
        } else {
            self.overlay = None;
            self.draw_logo(fonts, &mut list, &geometry, size, now);
        }
        list
    }

    fn draw_lyrics(&mut self, fonts: &Arc<Fonts>, list: &mut DrawList, geometry: &LyricGeometry, style: &LyricStyle, now: Instant) {
        let visible: Vec<(SlideText, f32, bool, Instant)> = self.lyrics.visible().map(|(l, incoming)| (l.slide.clone(), l.opacity.value(now), incoming, l.shown_at)).collect();
        if !visible.is_empty() {
            let layouts: Vec<(Arc<Fitted>, f32, bool, Instant)> =
                visible.iter().map(|(slide, progress, incoming, since)| (self.layout(fonts, slide, geometry, style.caps), *progress, *incoming, *since)).collect();
            let text_height = layouts.iter().map(|(l, ..)| l.height).fold(0.0, f32::max);
            let rect = geometry.text_box(style.vertical, text_height);
            list.fill(rect, style.box_color);
            list.border(rect, geometry.border, style.border_color);
            let (x, y) = (rect.x + geometry.border + geometry.padding_x, rect.y + geometry.border + geometry.padding_y);
            let transition = self.scene.transition;
            let inner = Rect::new(rect.x + geometry.border, rect.y + geometry.border, rect.w - 2.0 * geometry.border, rect.h - 2.0 * geometry.border);
            for (laid, progress, incoming, since) in &layouts {
                let mut look = transition.look(*incoming, *progress, inner);
                let reveal = style.text_in.filter(|_| *incoming).map(|t| Reveal {
                    kind: t.kind,
                    progress: now.saturating_duration_since(*since).as_secs_f32() * 1000.0 / t.ms.max(1.0),
                    rise: geometry.text_style.size * 0.3,
                });
                let reveal = reveal.filter(|r| !r.done());
                if reveal.is_some() && transition.kind == TransitionKind::Fade {
                    look.opacity = 1.0;
                }
                if look.hidden() {
                    continue;
                }
                list.set_clip(look.clip);
                let (color, effects) = (with_alpha(style.color, look.opacity), geometry.effects.with_alpha(look.opacity));
                let column = geometry.column_width();
                if let Some(band) = &style.band {
                    let pad = band.padding / 100.0 * geometry.text_style.size;
                    let columns = laid.parallel.is_some();
                    let span = if columns { (x, column) } else { (inner.x, inner.w) };
                    bands::draw(list, &laid.text, band, pad, (x, y), span, &look);
                    if let Some(parallel) = &laid.parallel {
                        let shifted = x + column + geometry.column_gap();
                        bands::draw(list, parallel, band, pad, (shifted, y), (shifted, column), &look);
                    }
                }
                let text = |list: &mut DrawList, layout: &Arc<TextLayout>, px: f32, py: f32, color, reveal, gradient| {
                    list.text_placed(layout, look.map(px, py), color, effects, Placement { scale: look.scale, reveal, gradient });
                };
                let gradient = style.gradient.map(|to| [to[0], to[1], to[2], 1.0]);
                text(list, &laid.text, x, y, color, reveal, gradient);
                if let Some(parallel) = &laid.parallel {
                    text(list, parallel, x + column + geometry.column_gap(), y, color, reveal, gradient);
                }
                if let Some(caption) = &laid.caption {
                    text(list, caption, x, y + laid.body_height + geometry.caption_gap(), with_alpha(style.color, look.opacity * 0.8), None, None);
                }
            }
            list.set_clip(None);
        }
        self.layouts.retain(|slide, _| visible.iter().any(|(s, ..)| s == slide));
    }

    fn draw_logo(&mut self, fonts: &Arc<Fonts>, list: &mut DrawList, geometry: &LyricGeometry, size: (u32, u32), now: Instant) {
        let w = size.0 as f32;
        if self.scene.display == Display::Logo {
            if self.scene.logo.is_some() {
                self.logo.draw(list, geometry.area, now);
            } else {
                let cq = w / 100.0;
                let laid = match &self.logo_text {
                    Some((width, laid)) if *width == size.0 => laid.clone(),
                    _ => {
                        let style = TextStyle { weight: 800, line_height: 15.0 * cq, align: TextAlign::Center, ..TextStyle::new("Geist", 10.0 * cq) };
                        let laid = Arc::new(layout(fonts, "MAGI", &style, Some(geometry.area.w)));
                        self.logo_text = Some((size.0, laid.clone()));
                        laid
                    }
                };
                let y = geometry.area.y + (geometry.area.h - laid.height) / 2.0;
                list.text(&laid, geometry.area.x, y, [1.0, 1.0, 1.0, 1.0]);
            }
        }
    }

    pub fn paint_motion(&mut self, gpu: &Gpu, painter: &mut Painter, fonts: &Arc<Fonts>, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView, format: wgpu::TextureFormat, area: [u32; 4]) {
        painter.clear = None;
        self.motion.paint(MotionContext { gpu, painter: &mut *painter, fonts, encoder: &mut *encoder, view, format, area, now_ms: now_ms() });
        if let Some(top) = self.overlay.take() {
            flush(gpu, encoder);
            painter.paint_in(&gpu.device, &gpu.queue, fonts, &top, view, area, encoder);
        }
        painter.clear = Some(wgpu::Color::BLACK);
    }

    pub(super) fn layout(&mut self, fonts: &Fonts, slide: &SlideText, geometry: &LyricGeometry, caps: bool) -> Arc<Fitted> {
        if let Some(laid) = self.layouts.get(slide) {
            return laid.clone();
        }
        let laid = Arc::new(fit(fonts, geometry, caps, slide));
        self.layouts.insert(slide.clone(), laid.clone());
        laid
    }
}
