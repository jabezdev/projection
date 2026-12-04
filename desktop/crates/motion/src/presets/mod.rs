mod block;
mod builders;
mod chars;
mod deco;
mod lines;
mod words;

use crate::model::MotionTemplate;

pub fn all() -> Vec<MotionTemplate> {
    vec![
        block::cut(),
        block::fade(),
        block::slide_up(),
        block::slide_side(),
        block::scale_pop(),
        block::blur_in(),
        chars::typewriter(),
        chars::char_fade_up(),
        chars::char_random(),
        chars::tracking_in(),
        words::word_fade_up(),
        words::word_mask_rise(),
        words::word_scale_in(),
        lines::line_stagger(),
        lines::current_line(),
        deco::lower_third(),
        deco::karaoke(),
        deco::glow_pulse(),
        deco::crossfade_update(),
        deco::ticker(),
    ]
}
