use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use crate::media::MediaTextures;
use crate::paint::{with_alpha, DrawList, Rect};
use crate::scene::{Activity, AnnouncementMode, Display, LyricStyle, MainScene, MediaLayer, TransitionKind};
use crate::text::{layout, Fonts, TextAlign, TextLayout, TextStyle};

use super::fit::{fit, Fitted, SlideText};
use super::motion::{flush, now_ms, MotionContext, MotionStage};
use super::overlays::OverlayRenderer;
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
    pub(super) logo_text: Option<(u32, String, Arc<TextLayout>)>,
    pub(super) motion: MotionStage,
    pub(super) overlays: OverlayRenderer,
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
            overlays: OverlayRenderer::default(),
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
            let logo = scene.logo.clone().map(|source| MediaLayer { source, fit: scene.logo_style.fit });
            self.logo.set(logo.as_ref(), media, now, fade);
        } else {
            self.logo.clear();
        }
        let fullscreen_announcement = scene.announcement.as_ref().is_some_and(|a| a.mode == AnnouncementMode::Fullscreen);
        let slide = if scene.display == Display::Live && !fullscreen_announcement {
            SlideText { text: scene.text.clone(), parallel: scene.parallel.clone(), caption: scene.caption.clone() }
        } else {
            SlideText::default()
        };
        self.lyrics.set(&slide, now, fade, scene.transition);
        self.motion.set(scene.motion.iter().chain(&scene.layered).cloned().collect());
        self.overlays.set_scene(scene.announcement.as_ref(), &scene.props, media, now, fade);
        self.scene = scene;
    }

    pub fn activity(&self, now: Instant) -> Activity {
        let lyrics = self.lyrics.running(now);
        self.background
            .activity(now)
            .and(self.logo.activity(now))
            .and(Activity { redraw: lyrics, settled: !lyrics, generation: 0, loading: false })
            .and(self.motion.activity(now_ms()))
            .and(self.overlays.activity(&self.scene.props, self.scene.audience_message.as_ref(), now))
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
        if self.scene.display == Display::Black {
            list.fill(full, [0.0, 0.0, 0.0, 1.0]);
        } else if self.scene.display == Display::Logo {
            list.fill(full, self.scene.logo_style.background);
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
        let target = if motion { &mut top } else { &mut list };
        self.draw_lyrics(fonts, target, &geometry, &style, now);
        self.draw_logo(fonts, target, &geometry, size, now);
        self.draw_overlays(fonts, target, size, now, fade);
        self.overlay = if motion { Some(top) } else { None };
        list
    }

    fn draw_overlays(&mut self, fonts: &Arc<Fonts>, list: &mut DrawList, size: (u32, u32), now: Instant, fade: f32) {
        if self.scene.display == Display::Black {
            return;
        }
        if self.scene.display != Display::Logo {
            if let Some(announcement) = self.scene.announcement.clone() {
                self.overlays.draw_announcement(list, fonts, size, &announcement, now, fade);
            }
        }
        if !self.scene.props.is_empty() {
            let props = self.scene.props.clone();
            self.overlays.draw_props(list, fonts, size, &props);
        }
        if let Some(message) = self.scene.audience_message.as_ref() {
            self.overlays.draw_audience_message(list, fonts, size, message);
        }
    }

    fn draw_lyrics(&mut self, fonts: &Arc<Fonts>, list: &mut DrawList, geometry: &LyricGeometry, style: &LyricStyle, now: Instant) {
        let visible: Vec<(SlideText, f32, bool)> = self.lyrics.visible().map(|(l, incoming)| (l.slide.clone(), l.opacity.value(now), incoming)).collect();
        if !visible.is_empty() {
            let layouts: Vec<(Arc<Fitted>, f32, bool)> =
                visible.iter().map(|(slide, progress, incoming)| (self.layout(fonts, slide, geometry, style.caps), *progress, *incoming)).collect();
            let text_height = layouts.iter().map(|(l, ..)| l.height).fold(0.0, f32::max);
            let rect = geometry.text_box(style.vertical, text_height);
            list.fill(rect, style.box_color);
            list.border(rect, geometry.border, style.border_color);
            let (x, y) = (rect.x + geometry.border + geometry.padding_x, rect.y + geometry.border + geometry.padding_y);
            let transition = self.scene.transition;
            let sliding = transition.kind == TransitionKind::Slide;
            let inner = Rect::new(rect.x + geometry.border, rect.y + geometry.border, rect.w - 2.0 * geometry.border, rect.h - 2.0 * geometry.border);
            if sliding {
                list.set_clip(Some(inner));
            }
            for (laid, progress, incoming) in &layouts {
                let (dx, dy) = if sliding { slide_offset(&transition, *incoming, *progress, inner) } else { (0.0, 0.0) };
                let opacity = if sliding { 1.0 } else { *progress };
                let (color, effects) = (with_alpha(style.color, opacity), geometry.effects.with_alpha(opacity));
                list.text_with_effects(&laid.text, x + dx, y + dy, color, effects);
                if let Some(parallel) = &laid.parallel {
                    list.text_with_effects(parallel, x + dx + geometry.column_width() + geometry.column_gap(), y + dy, color, effects);
                }
                if let Some(caption) = &laid.caption {
                    let caption_color = with_alpha(style.color, opacity * 0.8);
                    list.text_with_effects(caption, x + dx, y + dy + laid.body_height + geometry.caption_gap(), caption_color, effects);
                }
            }
            if sliding {
                list.set_clip(None);
            }
        }
        self.layouts.retain(|slide, _| visible.iter().any(|(s, ..)| s == slide));
    }

    fn draw_logo(&mut self, fonts: &Arc<Fonts>, list: &mut DrawList, geometry: &LyricGeometry, size: (u32, u32), now: Instant) {
        let w = size.0 as f32;
        if self.scene.display == Display::Logo {
            if self.scene.logo.is_some() {
                let scale = self.scene.logo_style.scale.clamp(0.1, 1.0);
                let area = if scale >= 0.999 {
                    geometry.area
                } else {
                    let lw = geometry.area.w * scale;
                    let lh = geometry.area.h * scale;
                    Rect::new(geometry.area.x + (geometry.area.w - lw) / 2.0, geometry.area.y + (geometry.area.h - lh) / 2.0, lw, lh)
                };
                self.logo.draw(list, area, now);
            } else {
                let cq = w / 100.0;
                let text = if self.scene.logo_style.standby_text.trim().is_empty() { "MAGI" } else { self.scene.logo_style.standby_text.trim() };
                let laid = match &self.logo_text {
                    Some((width, cached, laid)) if *width == size.0 && cached == text => laid.clone(),
                    _ => {
                        let style = TextStyle { weight: 800, line_height: 15.0 * cq, align: TextAlign::Center, ..TextStyle::new("Geist", 10.0 * cq) };
                        let laid = Arc::new(layout(fonts, text, &style, Some(geometry.area.w)));
                        self.logo_text = Some((size.0, text.to_string(), laid.clone()));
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
