use super::stage_starters::{stage_band, stage_speaker, stage_timer};
use super::{Build, BuildKind, Element, ElementContent, Layout, LayoutKind};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct StarterLayout {
    pub id: &'static str,
    pub name: &'static str,
    pub layout: Layout,
}

pub(super) fn layout(kind: LayoutKind, style: &[(&str, &str)], elements: Vec<Element>) -> Layout {
    Layout { kind, style: style.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), variables: Default::default(), slide_styles: Default::default(), elements }
}

fn bar(id: &str, rect: (i32, i32, i32, i32), color: &str, build: Build) -> Element {
    Element::new(id, "Bar", rect, ElementContent::Shape { radius: 0 }).styled(&[("boxColor", color), ("boxOpacity", "100")]).built(build)
}

fn name_bar() -> Layout {
    layout(
        LayoutKind::LowerThird,
        &[("font", "Geist")],
        vec![
            bar("panel", (80, 790, 560, 140), "#000000", Build::new(BuildKind::SlideRight, 0, 450)).styled(&[("boxOpacity", "75")]),
            bar("accent", (80, 790, 12, 140), "#f2c200", Build::new(BuildKind::Fade, 0, 300)),
            Element::field_box("name", "Name", (115, 800, 520, 70), "name", "Jane Doe").styled(&[("size", "3.6"), ("weight", "800"), ("align", "left"), ("vertical", "center")]).built(Build::new(BuildKind::SlideRight, 150, 450)),
            Element::field_box("role", "Role", (115, 868, 520, 50), "role", "Worship leader").styled(&[("size", "2.2"), ("color", "#d8d8d8"), ("align", "left"), ("vertical", "top"), ("weight", "700")]).built(Build::new(BuildKind::SlideRight, 300, 450)),
        ],
    )
}

fn scripture_strap() -> Layout {
    layout(
        LayoutKind::LowerThird,
        &[("align", "left"), ("vertical", "center")],
        vec![
            bar("panel", (0, 760, 1000, 240), "#000000", Build::new(BuildKind::Fade, 0, 400)).styled(&[("boxOpacity", "70")]),
            Element::field_box("reference", "Reference", (50, 775, 900, 60), "reference", "John 3:16").styled(&[("size", "2.4"), ("color", "#f2c200"), ("weight", "700")]).built(Build::new(BuildKind::Fade, 100, 400)),
            Element::field_box("text", "Verse", (50, 840, 900, 150), "text", "For God so loved the world").styled(&[("size", "2.6"), ("weight", "500"), ("lineHeight", "1.25")]).built(Build::new(BuildKind::Lines, 250, 700)),
        ],
    )
}

fn accent_strip() -> Layout {
    layout(
        LayoutKind::LowerThird,
        &[("align", "left"), ("vertical", "center")],
        vec![
            bar("strip", (0, 880, 1000, 8), "#f2c200", Build::new(BuildKind::SlideRight, 0, 500)),
            Element::field_box("line", "Text", (60, 900, 880, 80), "line", "Welcome to church").styled(&[("size", "3"), ("weight", "700"), ("textShadow", "true")]).built(Build::new(BuildKind::Fade, 200, 400)),
        ],
    )
}

fn plain_slide() -> Layout {
    layout(
        LayoutKind::Slide,
        &[("align", "center"), ("vertical", "center")],
        vec![Element::field_box("text", "Text", (50, 80, 900, 840), "text", "Slide text").styled(&[("size", "6"), ("weight", "700")])],
    )
}

fn title_slide() -> Layout {
    layout(
        LayoutKind::Slide,
        &[("align", "center"), ("vertical", "center")],
        vec![
            Element::field_box("title", "Title", (80, 330, 840, 200), "title", "Welcome").styled(&[("size", "8"), ("weight", "800")]).built(Build::new(BuildKind::Fade, 0, 500)),
            Element::field_box("subtitle", "Subtitle", (80, 540, 840, 100), "subtitle", "Sunday morning service").styled(&[("size", "3"), ("weight", "500"), ("color", "#e0e0e0")]).built(Build::new(BuildKind::Fade, 300, 500)),
        ],
    )
}

fn announcement_slide() -> Layout {
    layout(
        LayoutKind::Slide,
        &[("align", "left"), ("vertical", "top")],
        vec![
            Element::field_box("title", "Title", (70, 90, 860, 120), "title", "Announcement").styled(&[("size", "6"), ("weight", "800"), ("vertical", "center")]).built(Build::new(BuildKind::SlideRight, 0, 450)),
            Element::field_box("body", "Details", (70, 240, 560, 600), "body", "Details go here.\nA second line.").styled(&[("size", "3.2"), ("weight", "500"), ("lineHeight", "1.35")]).built(Build::new(BuildKind::Lines, 250, 900)),
            Element::new("code", "QR code", (690, 300, 240, 427), ElementContent::Qr { data: "https://example.org".into() }).built(Build::new(BuildKind::Zoom, 500, 450)),
            Element::field_box("caption", "Caption", (650, 740, 320, 80), "caption", "Scan to find out more").styled(&[("size", "2"), ("align", "center"), ("color", "#d0d0d0")]),
        ],
    )
}

fn quote_slide() -> Layout {
    layout(
        LayoutKind::Slide,
        &[("align", "center"), ("vertical", "center")],
        vec![
            Element::field_box("quote", "Quote", (100, 220, 800, 440), "quote", "A quote worth remembering").styled(&[("size", "5.2"), ("weight", "600"), ("italic", "true")]).built(Build::new(BuildKind::Fade, 0, 600)),
            Element::field_box("by", "Said by", (100, 700, 800, 80), "by", "Someone wise").styled(&[("size", "2.6"), ("color", "#f2c200"), ("weight", "700")]).built(Build::new(BuildKind::Fade, 400, 500)),
        ],
    )
}

fn two_columns() -> Layout {
    layout(
        LayoutKind::Slide,
        &[("align", "left"), ("vertical", "top")],
        vec![
            Element::field_box("heading", "Heading", (70, 70, 860, 120), "heading", "Two things").styled(&[("size", "5.5"), ("weight", "800"), ("align", "center"), ("vertical", "center")]),
            Element::field_box("left", "Left column", (70, 230, 410, 700), "left", "First point").styled(&[("size", "3.4"), ("weight", "500")]).built(Build::new(BuildKind::SlideUp, 200, 450)),
            Element::field_box("right", "Right column", (520, 230, 410, 700), "right", "Second point").styled(&[("size", "3.4"), ("weight", "500")]).built(Build::new(BuildKind::SlideUp, 500, 450)),
        ],
    )
}

fn stage_words() -> Layout {
    layout(
        LayoutKind::Stage,
        &[("color", "#ffffff")],
        vec![
            Element::text("title", "Song", (30, 30, 600, 70), "{item.title}").styled(&[("size", "2.4"), ("align", "left"), ("vertical", "center"), ("color", "#9a9a9a")]),
            Element::text("clock", "Clock", (700, 30, 270, 70), "{time}").styled(&[("size", "2.6"), ("align", "right"), ("vertical", "center"), ("weight", "700")]),
            Element::text("now", "Now", (30, 130, 940, 560), "{slide}").styled(&[("size", "5"), ("weight", "700"), ("align", "center"), ("vertical", "center")]),
            Element::text("next", "Next", (30, 730, 940, 230), "{next.slide}").styled(&[("size", "2.6"), ("align", "center"), ("vertical", "top"), ("color", "#8a8a8a")]),
        ],
    )
}

fn stage_message() -> Layout {
    layout(
        LayoutKind::Stage,
        &[("color", "#ffffff"), ("align", "center"), ("vertical", "center")],
        vec![
            Element::text("clock", "Clock", (300, 60, 400, 200), "{time}").styled(&[("size", "9"), ("weight", "700")]),
            Element::text("service", "Service", (100, 280, 800, 100), "{service.title}").styled(&[("size", "3"), ("color", "#9a9a9a")]),
            Element::text("message", "Message", (100, 420, 800, 500), "{message}").styled(&[("size", "5"), ("weight", "700"), ("color", "#f2c200")]),
        ],
    )
}

pub fn starter_layouts() -> Vec<StarterLayout> {
    let make = |id, name, layout| StarterLayout { id, name, layout };
    vec![
        make("starter.lower-name", "Name bar", name_bar()),
        make("starter.lower-scripture", "Scripture strap", scripture_strap()),
        make("starter.lower-strip", "Accent strip", accent_strip()),
        make("starter.slide-plain", "Plain text", plain_slide()),
        make("starter.slide-title", "Title slide", title_slide()),
        make("starter.slide-announcement", "Announcement with QR code", announcement_slide()),
        make("starter.slide-quote", "Quote", quote_slide()),
        make("starter.slide-columns", "Two columns", two_columns()),
        make("starter.stage-words", "Words and next", stage_words()),
        make("starter.stage-message", "Clock and message", stage_message()),
        make("starter.stage-band", "Band with timer", stage_band()),
        make("starter.stage-timer", "Big timer and clock", stage_timer()),
        make("starter.stage-speaker", "Speaker with notes", stage_speaker()),
    ]
}
