use std::sync::Arc;
use std::time::Instant;

use crossbeam::channel::bounded;

use crate::media::MediaTextures;
use crate::paint::{DrawList, Rect};
use crate::scene::{Activity, ConfidenceScene};
use crate::text::Fonts;

use super::*;

impl ConfidenceRenderer {
    pub fn set_scene(&mut self, scene: ConfidenceScene, media: &MediaTextures, now: Instant) {
        self.video.set(scene.media.as_ref(), media, now, scene.transition_ms);
        self.motion.set(scene.layout.iter().cloned().collect(), media);
        if scene.groups != self.scene.groups || scene.size != self.scene.size || scene.active != self.scene.active || scene.style != self.scene.style || scene.stage.is_empty() != self.scene.stage.is_empty() {
            self.revision += 1;
        }
        self.scene = scene;
    }

    pub fn activity(&self, now: Instant) -> Activity {
        let scrolling = self.scroll.running(now) || self.tape.running(now);
        let clock_changed = self.scene.style.clock && self.clock.as_ref().is_none_or(|(text, ..)| *text != tape::clock_text(self.scene.style.clock_24h));
        let timer_changed = self.scene.stage.timer.is_some_and(|t| self.timer.as_ref().is_none_or(|(text, ..)| *text != super::stage::timer_text(&t)));
        let marquee = self.message.as_ref().is_some_and(|m| m.scrolls);
        let built = self.building.as_ref().is_some_and(|(_, done)| !done.is_empty());
        let building = self.building.is_some();
        if self.scene.layout.is_some() {
            return self.motion.activity(crate::main_scene::now_ms());
        }
        self.video.activity(now).and(Activity {
            redraw: scrolling || clock_changed || timer_changed || built || marquee,
            settled: !scrolling && !building,
            generation: 0,
            loading: false,
        })
    }

    pub(super) fn update_layout(&mut self, fonts: &Arc<Fonts>, size: (u32, u32)) {
        let wanted: LayoutKey = (self.scene.groups.clone(), self.scene.size, self.scene.style.clone(), size);
        if let Some((key, done)) = &self.building {
            if *key != wanted {
                self.building = None;
            } else if let Ok(layout) = done.try_recv() {
                self.layout = Some(Arc::new(layout));
                self.building = None;
            }
        }
        let current = self.layout.as_ref().is_some_and(|l| l.groups == wanted.0 && l.scale == wanted.1 && l.style == wanted.2 && l.size == wanted.3);
        if current {
            self.active = self.scene.active;
            return;
        }
        if self.layout.is_none() {
            self.layout = Some(Arc::new(build_layout(fonts, &self.cache, &wanted.0, wanted.1, &wanted.2, size)));
            self.active = self.scene.active;
            return;
        }
        if self.building.is_none() {
            let (done_tx, done) = bounded(1);
            let (fonts, cache, (groups, scale, style, size)) = (fonts.clone(), self.cache.clone(), wanted.clone());
            let spawned = std::thread::Builder::new().name("confidence-layout".into()).spawn(move || {
                let _ = done_tx.send(build_layout(&fonts, &cache, &groups, scale, &style, size));
            });
            match spawned {
                Ok(_) => self.building = Some((wanted, done)),
                Err(e) => log::error!("Starting confidence layout: {e}"),
            }
        }
    }

    pub fn frame(&mut self, fonts: &Arc<Fonts>, size: (u32, u32), now: Instant) -> DrawList {
        if self.scene.layout.is_some() {
            let mut list = DrawList::new();
            list.fill(Rect::new(0.0, 0.0, size.0 as f32, size.1 as f32), rgb(BACKGROUND));
            return list;
        }
        self.video.update(now, self.scene.transition_ms);
        self.update_layout(fonts, size);
        let laid = self.layout.clone().expect("layout built");
        let m = Metrics::new(size, &laid.style).with_stage(!self.scene.stage.is_empty());
        self.focus(&m, size, now);
        let (scroll, tape) = (self.scroll.value(now), self.tape.value(now));
        let mut list = DrawList::new();
        let full = Rect::new(0.0, 0.0, m.w, m.h);
        list.fill(full, rgb(BACKGROUND));
        lyrics::draw_lyrics(&mut list, &laid, &m, scroll, self.active);
        self.draw_topbar(&mut list, fonts, &laid, &m, tape);
        let video_opacity = self.video.opacity(now);
        if video_opacity > 0.0 {
            list.fill(full, [0.0, 0.0, 0.0, video_opacity]);
            self.video.draw(&mut list, full, now);
        }
        self.draw_stage(&mut list, fonts, &m, size, now);
        list
    }

    pub(super) fn focus(&mut self, m: &Metrics, size: (u32, u32), now: Instant) {
        let laid = self.layout.clone().expect("layout built");
        if laid.groups != self.scene.groups || laid.style != self.scene.style || laid.size != size || self.focused == Some((self.revision, size)) {
            return;
        }
        let animate = self.focused.is_some_and(|(_, s)| s == size);
        self.focused = Some((self.revision, size));
        let Some((group, line)) = self.scene.active else { return };
        if let Some(row) = laid.rows.iter().find(|r| r.group == group && r.line == line) {
            let target = row.top + row.height / 2.0 - m.focus * m.scroll_height();
            self.scroll.scroll_to(target, now, animate);
        }
        let strip = m.w - m.tape_left();
        let Some(card) = laid.cards.iter().find(|c| c.group == Some(group)) else { return };
        let mut target = card.x - 0.25 * strip;
        if let Some(title) = laid.cards.iter().find(|c| c.group.is_none() && c.item == card.item) {
            if card.x + card.width - title.x <= 0.8 * strip {
                target = target.min(title.x);
            }
        }
        self.tape.scroll_to(target.clamp(0.0, (laid.tape_width - strip).max(0.0)), now, animate);
    }
}

impl ConfidenceRenderer {
    pub fn paint_motion(&mut self, gpu: &crate::Gpu, painter: &mut crate::paint::Painter, fonts: &Arc<Fonts>, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView, format: wgpu::TextureFormat, area: [u32; 4]) {
        if !self.motion.active() {
            return;
        }
        painter.clear = None;
        self.motion.paint(crate::main_scene::MotionContext { gpu, painter: &mut *painter, fonts, encoder: &mut *encoder, view, format, area, now_ms: crate::main_scene::now_ms() });
        crate::main_scene::flush(gpu, encoder);
        painter.clear = Some(wgpu::Color::BLACK);
    }
}
