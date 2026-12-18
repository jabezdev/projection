use protocol::{
    CaptureSource, LiveService, OutputConfig, PlaybackState, ProgramState,
    SessionItem, SessionItemKind,
};
use render_engine::{
    Display, MainScene, MediaLayer, MediaSource, VideoKey,
};

use super::*;

pub fn ambient_videos(scene: &MainScene) -> Vec<String> {
    let mut paths = Vec::new();
    if let Some(MediaLayer { source: MediaSource::Video(VideoKey::Ambient(path)), .. }) = &scene.background {
        paths.push(path.clone());
    }
    if let (Display::Logo, Some(MediaSource::Video(VideoKey::Ambient(path)))) = (scene.display, &scene.logo) {
        if !paths.contains(path) {
            paths.push(path.clone());
        }
    }
    if let Some(MediaSource::Video(VideoKey::Ambient(path))) = scene.announcement.as_ref().and_then(|a| a.image.as_ref()) {
        if !paths.contains(path) {
            paths.push(path.clone());
        }
    }
    for prop in &scene.props {
        if let render_engine::PropLayerKind::Image { source: MediaSource::Video(VideoKey::Ambient(path)), .. } = &prop.kind {
            if !paths.contains(path) {
                paths.push(path.clone());
            }
        }
    }
    paths
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct MediaPlan {
    pub ambient: Vec<String>,
    pub prepared_ambient: Vec<String>,
    pub foreground: Option<String>,
    pub images: Vec<String>,
    pub captures: Vec<CaptureSource>,
}

#[cfg(test)]
pub fn media_plan(config: &OutputConfig, main: &MainScene, program: &ProgramState, service: Option<&LiveService>, playback: Option<&PlaybackState>) -> MediaPlan {
    media_plan_for_scenes(config, std::slice::from_ref(main), program, service, playback)
}

pub fn media_plan_for_scenes(config: &OutputConfig, mains: &[MainScene], program: &ProgramState, service: Option<&LiveService>, playback: Option<&PlaybackState>) -> MediaPlan {
    let mut ambient = Vec::new();
    for main in mains {
        for path in ambient_videos(main) {
            if !ambient.contains(&path) {
                ambient.push(path);
            }
        }
    }
    let mut plan = MediaPlan { ambient, ..Default::default() };
    let add = |list: &mut Vec<String>, path: &str| {
        if !path.is_empty() && !list.iter().any(|p| p == path) {
            list.push(path.to_string());
        }
    };
    let logo = config.logo_path.trim();
    if is_video(logo) {
        add(&mut plan.prepared_ambient, logo);
    } else {
        add(&mut plan.images, logo);
    }
    let items = service.map(|s| s.items.as_slice()).unwrap_or_default();
    let current = program.active_item_id.as_ref().and_then(|id| items.iter().position(|item| &item.id == id));
    if let Some((source, options)) = current.and_then(|i| items[i].kind.capture_input(program.active_step_index)) {
        if options.projection || options.confidence {
            plan.captures.push(source.clone());
        }
    }
    if let Some(SessionItemKind::Presentation { slides, .. }) = current.map(|i| &items[i].kind) {
        let step = program.active_step_index.unwrap_or(0) as usize;
        for index in [step.wrapping_sub(1), step + 1] {
            if let Some(slide) = slides.get(index) {
                add(&mut plan.images, slide);
            }
        }
    }
    let cueable = |item: &&SessionItem| item.kind.is_cueable();
    let neighbors = match current {
        Some(i) => vec![items.iter().skip(i + 1).find(cueable), items.iter().take(i).rev().find(cueable)],
        None => vec![items.iter().find(cueable)],
    };
    for item in neighbors.into_iter().flatten() {
        match &item.kind {
            SessionItemKind::Image { path, .. } => add(&mut plan.images, path),
            SessionItemKind::Presentation { path, slides, .. } => add(&mut plan.images, slides.first().unwrap_or(path)),
            SessionItemKind::Video { path, .. } => {
                if plan.foreground.is_none() && playback.is_none_or(|p| p.path != *path) {
                    plan.foreground = Some(path.clone());
                }
            }
            SessionItemKind::Text { .. } | SessionItemKind::Audio { .. } | SessionItemKind::Capture { .. } | SessionItemKind::Section {} => {}
        }
        if let Some(background) = item.background.as_deref().filter(|b| !b.starts_with(protocol::SHADER_PREFIX)) {
            if is_video(background) {
                add(&mut plan.prepared_ambient, background);
            } else {
                add(&mut plan.images, background);
            }
        }
    }
    plan.prepared_ambient.retain(|path| !plan.ambient.contains(path));
    plan
}

pub fn extend_media_plan_for_overlays(plan: &mut MediaPlan, overlays: &protocol::OverlaysConfig, program: &ProgramState) {
    let (images, ambient) = overlay_media_paths(overlays, program);
    for path in images {
        if !plan.images.contains(&path) {
            plan.images.push(path);
        }
    }
    for path in ambient {
        if !plan.ambient.contains(&path) && !plan.prepared_ambient.contains(&path) {
            plan.prepared_ambient.push(path);
        }
    }
}
