use super::starters::layout;
use super::{Element, ElementContent, Layout, LayoutKind};

fn picture(id: &str, name: &str, rect: (i32, i32, i32, i32), token: &str) -> Element {
    Element::new(id, name, rect, ElementContent::Image { path: token.into(), fit: Default::default() })
}

pub(super) fn stage_timer() -> Layout {
    layout(
        LayoutKind::Stage,
        &[("color", "#ffffff"), ("align", "center"), ("vertical", "center")],
        vec![
            Element::text("timer", "Timer", (100, 130, 800, 420), "{timer|--:--}").styled(&[("size", "18"), ("weight", "800")]),
            Element::text("label", "Timer status", (100, 560, 800, 90), "{timer.label}").styled(&[("size", "3.4"), ("weight", "700"), ("color", "#9a9a9a")]),
            Element::text("clock", "Clock", (100, 690, 800, 120), "{time.24}").styled(&[("size", "6"), ("weight", "600"), ("color", "#9a9a9a")]),
            Element::text("message", "Message", (50, 830, 900, 150), "{message}").styled(&[("size", "3.6"), ("weight", "700"), ("color", "#f2c200")]),
        ],
    )
}

pub(super) fn stage_band() -> Layout {
    layout(
        LayoutKind::Stage,
        &[("color", "#ffffff")],
        vec![
            Element::text("title", "Song", (30, 30, 520, 70), "{item.title}").styled(&[("size", "2.4"), ("align", "left"), ("vertical", "center"), ("color", "#9a9a9a")]),
            Element::text("timer", "Timer", (560, 30, 220, 70), "{timer}").styled(&[("size", "2.8"), ("weight", "800"), ("align", "right"), ("vertical", "center")]),
            Element::text("clock", "Clock", (790, 30, 180, 70), "{time.24}").styled(&[("size", "2.6"), ("weight", "700"), ("align", "right"), ("vertical", "center")]),
            Element::text("now", "Now", (30, 120, 940, 520), "{slide}").styled(&[("size", "5"), ("weight", "700"), ("align", "center"), ("vertical", "center")]),
            Element::text("next", "Next", (30, 660, 940, 220), "{next.slide}").styled(&[("size", "2.6"), ("align", "center"), ("vertical", "top"), ("color", "#8a8a8a")]),
            Element::text("message", "Message", (30, 890, 940, 90), "{message}").styled(&[("size", "3"), ("weight", "700"), ("align", "center"), ("vertical", "center"), ("color", "#f2c200")]),
        ],
    )
}

pub(super) fn stage_speaker() -> Layout {
    layout(
        LayoutKind::Stage,
        &[("color", "#ffffff")],
        vec![
            picture("now", "Slide on screen", (30, 100, 560, 480), "{slide.image}"),
            picture("next", "Next slide", (620, 100, 350, 300), "{next.image}"),
            Element::text("count", "Slide number", (620, 410, 350, 60), "Slide {slide.number|-} of {slide.count|-}").styled(&[("size", "2"), ("align", "left"), ("vertical", "center"), ("color", "#9a9a9a")]),
            Element::text("timer", "Timer", (30, 20, 400, 70), "{timer|--:--}").styled(&[("size", "4"), ("weight", "800"), ("align", "left"), ("vertical", "center")]),
            Element::text("clock", "Clock", (770, 20, 200, 70), "{time.24}").styled(&[("size", "3"), ("weight", "700"), ("align", "right"), ("vertical", "center")]),
            Element::text("notes", "Speaker notes", (30, 610, 940, 300), "{notes}").styled(&[("size", "3"), ("weight", "500"), ("align", "left"), ("vertical", "top"), ("color", "#e8e8e8")]),
            Element::text("message", "Message", (30, 920, 940, 70), "{message}").styled(&[("size", "2.6"), ("weight", "700"), ("align", "left"), ("vertical", "center"), ("color", "#f2c200")]),
        ],
    )
}
