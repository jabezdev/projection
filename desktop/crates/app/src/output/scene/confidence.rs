use protocol::{
    DisplayMode, LiveService, OutputConfig, PlaybackState, ProgramState, SessionItemKind,
};
use render_engine::{
    css_color, ConfidenceGroup, ConfidenceScene, MediaLayer, MediaSource, StageClock, StageOverlay,
};

use super::*;

pub fn confidence_sample_scene(config: &OutputConfig) -> ConfidenceScene {
    let group = |item: &str, code: &str, title: &str, color: &str, lines: &[&str]| ConfidenceGroup {
        key: format!("{item}-{code}"),
        item: item.into(),
        code: code.into(),
        title: title.into(),
        color: css_color(color, [1.0; 4]),
        lines: lines.iter().map(|l| l.to_string()).collect(),
        media: false,
    };
    ConfidenceScene {
        groups: vec![
            group("1", "V1", "Your Love Never Fails", "#4f91e8", &["Nothing can separate\nEven if I ran away", "Your love never fails"]),
            group("1", "C1", "Your Love Never Fails", "#e76774", &["Your love never fails\nIt never gives up", "It never runs out on me"]),
            group("1", "BR1", "Your Love Never Fails", "#aa84df", &["You make all things work together for my good"]),
            ConfidenceGroup { media: true, ..group("2", "Video", "Announcements", NON_SONG_COLOR, &["Announcements"]) },
            group("3", "V1", "Goodness of God", "#4f91e8", &["I love You, Lord\nFor Your mercy never fails me"]),
        ],
        active: Some((1, 0)),
        size: config.confidence_size as f32,
        media: None,
        transition_ms: config.confidence_transition as f32,
        style: confidence_style(config),
        stage: StageOverlay::default(),
    }
}

pub fn confidence_groups(service: Option<&LiveService>) -> Vec<(String, usize, ConfidenceGroup)> {
    let mut groups = Vec::new();
    for item in service.map(|s| s.items.as_slice()).unwrap_or_default() {
        let title = item.title.clone().filter(|t| !t.is_empty());
        let (code, steps) = match &item.kind {
            SessionItemKind::Text { steps, .. } => ("Text", steps),
            SessionItemKind::Image { .. } => ("Image", &Vec::new()),
            SessionItemKind::Video { .. } => ("Video", &Vec::new()),
            SessionItemKind::Audio { .. } => ("Audio", &Vec::new()),
            SessionItemKind::Presentation { .. } => ("Slides", &Vec::new()),
            SessionItemKind::Capture { .. } => ("Capture", &Vec::new()),
            SessionItemKind::Section {} => continue,
        };
        let plain = |code: &str, lines: Vec<String>, media: bool| ConfidenceGroup {
            key: item.id.clone(),
            item: item.id.clone(),
            code: code.into(),
            title: title.clone().unwrap_or_default(),
            color: css_color(NON_SONG_COLOR, [1.0; 4]),
            lines,
            media,
        };
        if code != "Text" {
            let label = title.clone().unwrap_or_else(|| code.to_string());
            groups.push((item.id.clone(), 0, ConfidenceGroup { title: label.clone(), ..plain(code, vec![label], true) }));
            continue;
        }
        let Some(song) = &item.song else {
            groups.push((item.id.clone(), 0, plain(code, steps.clone(), false)));
            continue;
        };
        let mut first_step = 0;
        for (occurrence, section) in song.sections.iter().enumerate() {
            let lines = section.slides();
            groups.push((
                item.id.clone(),
                first_step,
                ConfidenceGroup {
                    key: format!("{}-{occurrence}", item.id),
                    code: section.code(),
                    color: css_color(section.color(), [1.0; 4]),
                    lines: lines.clone(),
                    ..plain("", Vec::new(), false)
                },
            ));
            first_step += lines.len();
        }
    }
    groups
}

#[cfg(test)]
pub fn confidence_scene(config: &OutputConfig, program: &ProgramState, service: Option<&LiveService>, playback: Option<&PlaybackState>) -> ConfidenceScene {
    let default_stage = protocol::OutputDef::new(protocol::MAIN_STAGE, "Confidence", protocol::OutputKind::Stage);
    output_confidence_scene(config, &default_stage, program, service, playback)
}

pub fn output_confidence_scene(
    config: &OutputConfig,
    output: &protocol::OutputDef,
    program: &ProgramState,
    service: Option<&LiveService>,
    playback: Option<&PlaybackState>,
) -> ConfidenceScene {
    let groups = confidence_groups(service);
    let step = program.active_step_index.unwrap_or(0) as usize;
    let active = program.active_item_id.as_ref().and_then(|id| {
        groups
            .iter()
            .position(|(item, start, g)| item == id && step >= *start && step < start + g.lines.len())
            .map(|index| (index, step - groups[index].1))
    });
    let item = active_item(program, service);
    let live = program.display == DisplayMode::Live && output.layers.background;
    let shows_video = live && matches!(item.map(|i| &i.kind), Some(SessionItemKind::Video { options, .. }) if options.confidence);
    let image = match item.map(|i| &i.kind) {
        Some(SessionItemKind::Image { path, options }) if live && options.confidence && !path.is_empty() => {
            Some(MediaLayer { source: MediaSource::Image(path.clone()), fit: media_fit(options.fit, Fit::Contain) })
        }
        _ => None,
    };
    let capture = capture_on(item, program, true).filter(|_| live).map(|(key, fit)| MediaLayer { source: MediaSource::Video(key), fit });
    let stage = if output.layers.overlays { stage_overlay(program) } else { StageOverlay::default() };
    ConfidenceScene {
        groups: groups.into_iter().map(|(_, _, g)| g).collect(),
        active,
        size: config.confidence_size as f32,
        media: capture.or(image).or_else(|| shows_video.then(|| foreground_video(item, playback)).flatten().map(|key| MediaLayer { source: MediaSource::Video(key), fit: Fit::Contain })),
        transition_ms: config.confidence_transition as f32,
        style: confidence_style(config),
        stage,
    }
}

pub fn stage_overlay(program: &ProgramState) -> StageOverlay {
    if program.cleared.messages {
        return StageOverlay::default();
    }
    let stage = &program.stage;
    StageOverlay {
        message: stage.message.clone(),
        timer: stage.timer.map(|t| StageClock { remaining_ms: t.remaining_ms, ends_at_ms: t.running_since_ms.map(|since| since + t.remaining_ms) }),
    }
}
