use crate::scene::ConfidenceStyle;

pub(super) struct Metrics {
    pub(super) cq: f32,
    pub(super) w: f32,
    pub(super) h: f32,
    pub(super) clock: bool,
    pub(super) tape: bool,
    pub(super) focus: f32,
    pub(super) footer: f32,
}

impl Metrics {
    pub(super) fn new(size: (u32, u32), style: &ConfidenceStyle) -> Self {
        Self { cq: size.0 as f32 / 100.0, w: size.0 as f32, h: size.1 as f32, clock: style.clock, tape: style.tape, focus: style.focus.clamp(0.1, 0.9), footer: 0.0 }
    }
    pub(super) fn with_stage(mut self, shown: bool) -> Self {
        self.footer = if shown { (10.5 * self.cq).max(44.0) } else { 0.0 };
        self
    }
    pub(super) fn footer_top(&self) -> f32 {
        self.h - self.footer
    }
    pub(super) fn timer_width(&self, text_width: f32) -> f32 {
        (text_width + 6.0 * self.cq).max(24.0 * self.cq).min(0.6 * self.w)
    }
    pub(super) fn bar(&self) -> bool {
        self.clock || self.tape
    }
    pub(super) fn topbar(&self) -> f32 {
        if self.bar() { (7.0 * self.cq).max(24.0) } else { 0.0 }
    }
    pub(super) fn scroll_top(&self) -> f32 {
        self.topbar()
    }
    pub(super) fn scroll_height(&self) -> f32 {
        (self.h - self.scroll_top() - self.footer).max(0.0)
    }
    pub(super) fn clock_width(&self) -> f32 {
        if self.clock { 15.0 * self.cq } else { 0.0 }
    }
    pub(super) fn tape_left(&self) -> f32 {
        self.clock_width()
    }
    pub(super) fn lead(&self) -> f32 {
        2.0 * self.cq
    }
    pub(super) fn gap(&self) -> f32 {
        0.5 * self.cq
    }
    pub(super) fn row_pad(&self) -> f32 {
        1.1 * self.cq
    }
    pub(super) fn header(&self) -> f32 {
        6.5 * self.cq
    }
    pub(super) fn aside(&self) -> f32 {
        7.0 * self.cq
    }
    pub(super) fn marker(&self) -> f32 {
        0.7 * self.cq
    }
    pub(super) fn text_x(&self) -> f32 {
        self.aside() + 3.0 * self.cq
    }
    pub(super) fn text_width(&self) -> f32 {
        (self.w - self.text_x() - 3.0 * self.cq).max(1.0)
    }
}
