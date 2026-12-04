use super::builders::*;
use crate::model::*;

pub fn lower_third() -> MotionTemplate {
    let mut bar = shape("bar", 12.0, 150.0, BAR);
    bar.transform.position = Prop::Static([160.0, 900.0]);
    bar.transform.scale = anim(vec![
        (0.0, [1.0, 0.0], ease_out()),
        (0.4, [1.0, 1.0], Ease::Hold),
        (0.4, [1.0, 1.0], ease_in()),
        (0.8, [1.0, 0.0], Ease::Linear),
    ]);
    let mut name = text("name", "name", 64.0, 700);
    name.transform.position = Prop::Static([200.0, 870.0]);
    let mut title = text("title", "title", 36.0, 400);
    title.transform.position = Prop::Static([200.0, 940.0]);
    for l in [&mut name, &mut title] {
        if let LayerKind::Text { align, .. } = &mut l.kind {
            *align = TextAlign::Left;
        }
        l.masks.push(Mask { path: ShapePath::Rect { w: 1200.0, h: 120.0, radius: 0.0 }, feather: Prop::Static(0.0), inverted: false, opacity: Prop::Static(1.0) });
        l.transform.opacity = fade_in_out(0.7, 0.4);
    }
    name.transform.position = anim(vec![
        (0.0, [140.0, 870.0], ease_out()),
        (0.7, [200.0, 870.0], Ease::Hold),
        (0.7, [200.0, 870.0], ease_in()),
        (1.1, [140.0, 870.0], Ease::Linear),
    ]);
    template("preset.lower-third", "Bar wipe lower third", 0.7, 0.4, vec![field("name", "Name", "Jane Doe"), field("title", "Title", "Worship Leader")], vec![bar, name, title])
}

pub fn karaoke() -> MotionTemplate {
    let base = {
        let mut l = line_layer();
        if let LayerKind::Text { color, .. } = &mut l.kind {
            *color = Prop::Static(DIM);
        }
        l.id = "base".into();
        l
    };
    let mut fill = line_layer();
    fill.id = "fill".into();
    if let LayerKind::Text { color, .. } = &mut fill.kind {
        *color = Prop::Static(YELLOW);
    }
    fill.masks.push(Mask { path: ShapePath::Rect { w: 1700.0, h: 160.0, radius: 0.0 }, feather: Prop::Static(12.0), inverted: false, opacity: Prop::Static(1.0) });
    let sel = selector(RangeBasis::Chars, SelectorShape::RampDown, anim(vec![(0.0, 0.0, Ease::Linear), (3.0, 100.0, Ease::Linear)]));
    fill.animators.push(animator("Sweep", sel, AnimatorProps { opacity: Some(Prop::Static(0.0)), ..AnimatorProps::default() }));
    let mut t = lyric("preset.karaoke", "Karaoke fill", 3.0, 0.3, base);
    t.layers.push(fill);
    t.layers[0].transform.opacity = fade_in_out(0.0, 0.3);
    t
}

pub fn glow_pulse() -> MotionTemplate {
    let mut layer = with_opacity(line_layer(), fade_in_out(0.4, 0.3));
    layer.effects.push(Effect::Glow {
        radius: anim(vec![(0.0, 8.0, ease_both()), (0.4, 28.0, ease_both()), (0.8, 8.0, Ease::Linear)]),
        intensity: anim(vec![(0.0, 0.3, ease_both()), (0.4, 1.0, ease_both()), (0.8, 0.3, Ease::Linear)]),
        color: Prop::Static(YELLOW),
    });
    layer.effects.push(Effect::DropShadow { offset: Prop::Static([0.0, 6.0]), radius: Prop::Static(12.0), color: Prop::Static([0.0, 0.0, 0.0, 1.0]), opacity: Prop::Static(0.6) });
    let mut t = lyric("preset.glow-pulse", "Glow pulse loop", 0.4, 0.3, layer);
    t.duration_update = 0.8;
    t
}

pub fn crossfade_update() -> MotionTemplate {
    let mut t = lyric("preset.crossfade", "Crossfade update", 0.4, 0.3, with_opacity(line_layer(), fade_in_out(0.4, 0.3)));
    t.duration_update = 0.4;
    let mut next = line_layer();
    next.id = "next".into();
    next.name = "next".into();
    if let LayerKind::Text { field, .. } = &mut next.kind {
        *field = "next".into();
    }
    next.transform.opacity = anim(vec![(0.0, 0.0, Ease::Hold), (0.7, 0.0, ease_out()), (1.1, 1.0, Ease::Linear)]);
    t.layers[0].transform.opacity = anim(vec![
        (0.0, 0.0, ease_out()),
        (0.4, 1.0, Ease::Hold),
        (0.4, 1.0, ease_in()),
        (0.7, 0.0, Ease::Hold),
        (0.7, 0.0, Ease::Linear),
        (1.1, 0.0, Ease::Linear),
    ]);
    t.layers.push(next);
    t.fields.push(field("next", "Next line", "That saved a wretch like me"));
    t
}

pub fn ticker() -> MotionTemplate {
    let mut strip = shape("strip", 1920.0, 90.0, [0.0, 0.0, 0.0, 0.7]);
    strip.transform.position = Prop::Static([960.0, 1035.0]);
    strip.transform.opacity = fade_in_out(0.4, 0.3);
    let mut msg = text("message", "message", 44.0, 500);
    if let LayerKind::Text { align, box_width, .. } = &mut msg.kind {
        *align = TextAlign::Left;
        *box_width = None;
    }
    msg.transform.position = anim(vec![(0.0, [1960.0, 1035.0], Ease::Linear), (10.0, [-1400.0, 1035.0], Ease::Linear)]);
    msg.masks.push(Mask { path: ShapePath::Rect { w: 1920.0, h: 90.0, radius: 0.0 }, feather: Prop::Static(0.0), inverted: false, opacity: Prop::Static(1.0) });
    let mut t = template("preset.ticker", "Ticker", 0.4, 0.3, vec![field("message", "Message", "Welcome to the service. Please silence your phones.")], vec![strip, msg]);
    t.duration_update = 10.0;
    t
}
