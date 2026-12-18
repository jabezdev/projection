use protocol::{
    AnnouncementDisplayMode, BackgroundFit, DisplayMode, MessagePosition, MessageSeverity, MessageStyle,
    OutputConfig, OutputDef, OverlayAnchor as ProtoAnchor, OverlaysConfig, ProgramState, PropKind,
};
use render_engine::{
    css_color, AnnouncementLayer, AnnouncementMode, AudienceMessageLayer, AudienceMessagePosition,
    AudienceMessageStyle, Fit, LogoStyle, MediaSource, OverlayAnchor, PropLayer, PropLayerKind, Rgba, VideoKey,
};

use super::is_video;

fn with_opacity(mut color: Rgba, opacity_pct: f64) -> Rgba {
    color[3] = (opacity_pct / 100.0).clamp(0.0, 1.0) as f32;
    color
}

fn map_anchor(anchor: ProtoAnchor) -> OverlayAnchor {
    match anchor {
        ProtoAnchor::TopLeft => OverlayAnchor::TopLeft,
        ProtoAnchor::TopCenter => OverlayAnchor::TopCenter,
        ProtoAnchor::TopRight => OverlayAnchor::TopRight,
        ProtoAnchor::Center => OverlayAnchor::Center,
        ProtoAnchor::BottomLeft => OverlayAnchor::BottomLeft,
        ProtoAnchor::BottomCenter => OverlayAnchor::BottomCenter,
        ProtoAnchor::BottomRight => OverlayAnchor::BottomRight,
    }
}

fn media_source(path: &str) -> MediaSource {
    if is_video(path) {
        MediaSource::Video(VideoKey::Ambient(path.to_string()))
    } else {
        MediaSource::Image(path.to_string())
    }
}

pub fn build_logo_style(overlays: &OverlaysConfig) -> LogoStyle {
    let logo = &overlays.logo;
    LogoStyle {
        background: css_color(&logo.background_color, [0.0, 0.0, 0.0, 1.0]),
        fit: Fit::cover(logo.fit == BackgroundFit::Cover),
        scale: (logo.scale_pct / 100.0).clamp(0.1, 1.0) as f32,
        standby_text: logo.standby_text.clone(),
    }
}

pub fn is_black_preset(program: &ProgramState) -> bool {
    program.display == DisplayMode::Black
        || (program.cleared.background
            && program.cleared.slide
            && program.cleared.graphics
            && program.cleared.lower_third
            && program.cleared.overlays)
}

pub fn build_audience_message(output: &OutputDef, program: &ProgramState) -> Option<AudienceMessageLayer> {
    if program.cleared.messages || is_black_preset(program) {
        return None;
    }
    let msg = program.audience_message.as_ref()?;
    if !msg.targets.matches(output) {
        return None;
    }
    let (background, accent) = match msg.severity {
        MessageSeverity::Normal => ([0.08, 0.09, 0.12, 0.92], css_color("#60a5fa", [0.38, 0.65, 0.98, 1.0])),
        MessageSeverity::Notice => ([0.14, 0.11, 0.05, 0.94], css_color("#f4b942", [0.96, 0.73, 0.26, 1.0])),
        MessageSeverity::Urgent => ([0.24, 0.06, 0.07, 0.95], css_color("#f9593a", [0.98, 0.35, 0.23, 1.0])),
    };
    Some(AudienceMessageLayer {
        text: msg.text.clone(),
        style: match msg.style {
            MessageStyle::Banner => AudienceMessageStyle::Banner,
            MessageStyle::Ticker => AudienceMessageStyle::Ticker,
            MessageStyle::Corner => AudienceMessageStyle::Corner,
        },
        position: match msg.position {
            MessagePosition::Top => AudienceMessagePosition::Top,
            MessagePosition::Bottom => AudienceMessagePosition::Bottom,
            MessagePosition::TopLeft => AudienceMessagePosition::TopLeft,
            MessagePosition::TopRight => AudienceMessagePosition::TopRight,
            MessagePosition::BottomLeft => AudienceMessagePosition::BottomLeft,
            MessagePosition::BottomRight => AudienceMessagePosition::BottomRight,
        },
        background,
        color: [1.0, 1.0, 1.0, 1.0],
        accent,
        started_at_ms: msg.started_at_ms,
        ticker_speed: msg.ticker_speed as f32,
    })
}

pub fn build_props(config: &OutputConfig, overlays: &OverlaysConfig, output: &OutputDef, program: &ProgramState, on_logo: bool) -> Vec<PropLayer> {
    if !output.layers.overlays || is_black_preset(program) {
        return Vec::new();
    }
    let mut result = Vec::new();
    if overlays.logo.watermark_enabled && !on_logo {
        let logo_path = config.logo_path.trim();
        if !logo_path.is_empty() && output.shows_background() {
            result.push(PropLayer {
                id: "__watermark".into(),
                kind: PropLayerKind::Image {
                    source: media_source(logo_path),
                    scale: (overlays.logo.watermark_scale_pct / 100.0).clamp(0.04, 0.4) as f32,
                    opacity: (overlays.logo.watermark_opacity / 100.0).clamp(0.05, 1.0) as f32,
                },
                anchor: map_anchor(overlays.logo.watermark_anchor),
                margin_x: 0.025,
                margin_y: 0.03,
                background: [0.0; 4],
                color: [1.0; 4],
                accent: [0.0; 4],
                font_size_pct: 2.0,
            });
        }
    }
    for active in &program.active_props {
        if program.cleared.overlays && !active.locked {
            continue;
        }
        let Some(def) = overlays.props.iter().find(|p| p.id == active.prop_id) else {
            continue;
        };
        if !def.targets.matches(output) {
            continue;
        }
        let kind = match &def.content {
            PropKind::LogoBadge { path, scale_pct, opacity } => {
                let effective = if path.trim().is_empty() { config.logo_path.trim() } else { path.trim() };
                if effective.is_empty() {
                    continue;
                }
                PropLayerKind::Image {
                    source: media_source(effective),
                    scale: (*scale_pct / 100.0).clamp(0.04, 1.0) as f32,
                    opacity: (*opacity / 100.0).clamp(0.05, 1.0) as f32,
                }
            }
            PropKind::Image { path, scale_pct, opacity } => {
                let effective = path.trim();
                if effective.is_empty() {
                    continue;
                }
                PropLayerKind::Image {
                    source: media_source(effective),
                    scale: (*scale_pct / 100.0).clamp(0.04, 1.0) as f32,
                    opacity: (*opacity / 100.0).clamp(0.05, 1.0) as f32,
                }
            }
            PropKind::Clock { format_24h, show_seconds, label } => PropLayerKind::Clock {
                format_24h: *format_24h,
                show_seconds: *show_seconds,
                label: label.clone(),
            },
            PropKind::Countdown { label } => {
                let Some(timer) = program.stage.timer else { continue };
                PropLayerKind::Countdown {
                    label: label.clone(),
                    remaining_ms: timer.remaining_ms,
                    ends_at_ms: timer.running_since_ms.map(|since| since + timer.remaining_ms),
                }
            }
            PropKind::TextBanner { text, subtext } => PropLayerKind::TextBanner { text: text.clone(), subtext: subtext.clone() },
            PropKind::Ticker { text, speed } => PropLayerKind::Ticker {
                text: text.clone(),
                speed: *speed as f32,
                started_at_ms: active.started_at_ms,
            },
        };
        result.push(PropLayer {
            id: def.id.clone(),
            kind,
            anchor: map_anchor(def.anchor),
            margin_x: (def.margin_x / 100.0) as f32,
            margin_y: (def.margin_y / 100.0) as f32,
            background: with_opacity(css_color(&def.style.background, [0.08, 0.08, 0.1, 1.0]), def.style.background_opacity),
            color: css_color(&def.style.color, [1.0, 1.0, 1.0, 1.0]),
            accent: css_color(&def.style.accent, [0.96, 0.73, 0.26, 1.0]),
            font_size_pct: def.style.font_size_pct as f32,
        });
    }
    result
}

pub fn build_announcement(overlays: &OverlaysConfig, output: &OutputDef, program: &ProgramState) -> Option<AnnouncementLayer> {
    if !output.layers.overlays || program.cleared.overlays || is_black_preset(program) || program.display == DisplayMode::Logo {
        return None;
    }
    for active in &program.announcements {
        if !active.targets.matches(output) {
            continue;
        }
        let Some(loop_def) = overlays.announcements.iter().find(|l| l.id == active.loop_id) else {
            continue;
        };
        let enabled = loop_def.enabled_slides();
        if enabled.is_empty() {
            continue;
        }
        let idx = active.slide_index % enabled.len();
        let slide = enabled[idx];
        return Some(AnnouncementLayer {
            mode: match loop_def.display_mode {
                AnnouncementDisplayMode::Fullscreen => AnnouncementMode::Fullscreen,
                AnnouncementDisplayMode::Banner => AnnouncementMode::Banner,
                AnnouncementDisplayMode::CornerCard => AnnouncementMode::CornerCard,
            },
            title: slide.title.clone(),
            body: slide.body.clone(),
            image: slide.image_path.as_deref().map(str::trim).filter(|p| !p.is_empty()).map(media_source),
            slide_index: idx,
            slide_count: enabled.len(),
            background: [0.06, 0.08, 0.12, 0.96],
            color: [1.0, 1.0, 1.0, 1.0],
            accent: css_color("#f4b942", [0.96, 0.73, 0.26, 1.0]),
        });
    }
    None
}

pub fn overlay_media_paths(overlays: &OverlaysConfig, program: &ProgramState) -> (Vec<String>, Vec<String>) {
    let mut images = Vec::new();
    let mut ambient = Vec::new();
    let mut push = |path: &str| {
        let p = path.trim();
        if p.is_empty() {
            return;
        }
        if is_video(p) {
            if !ambient.iter().any(|x| x == p) {
                ambient.push(p.to_string());
            }
        } else if !images.iter().any(|x| x == p) {
            images.push(p.to_string());
        }
    };
    for active in &program.active_props {
        if let Some(def) = overlays.props.iter().find(|p| p.id == active.prop_id) {
            match &def.content {
                PropKind::Image { path, .. } | PropKind::LogoBadge { path, .. } => push(path),
                _ => {}
            }
        }
    }
    for active in &program.announcements {
        if let Some(loop_def) = overlays.announcements.iter().find(|l| l.id == active.loop_id) {
            for slide in loop_def.enabled_slides() {
                if let Some(path) = &slide.image_path {
                    push(path);
                }
            }
        }
    }
    (images, ambient)
}
