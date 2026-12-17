use protocol::model::{first_chord_of, ChordPlan, ChordStyle};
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
        ..Default::default()
    };
    let mut chorus = group("1", "C1", "Your Love Never Fails", "#e76774", &["Your love never fails\nIt never gives up", "It never runs out on me"]);
    chorus.chords = vec![vec![(0, 0, "G".into()), (0, 16, "C".into()), (1, 9, "Em7".into())], vec![(0, 0, "D".into())]];
    chorus.note = "Build on repeat".into();
    ConfidenceScene {
        groups: vec![
            group("1", "V1", "Your Love Never Fails", "#4f91e8", &["Nothing can separate\nEven if I ran away", "Your love never fails"]),
            chorus,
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

pub fn confidence_groups(service: Option<&LiveService>, style: ChordStyle) -> Vec<(String, usize, ConfidenceGroup)> {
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
            ..Default::default()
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
        let plan = song_chord_plan(song, style);
        let song_note = song.notes.as_deref().map(str::trim).filter(|n| !n.is_empty());
        if song.has_title_slide {
            let line = steps.first().cloned().unwrap_or_else(|| song.title.clone());
            groups.push((
                item.id.clone(),
                0,
                ConfidenceGroup {
                    key: format!("{}-title", item.id),
                    code: "TTL".into(),
                    note: song_note.unwrap_or_default().to_string(),
                    ..plain("TTL", vec![line], false)
                },
            ));
            first_step += 1;
        }
        for (occurrence, section) in song.sections.iter().enumerate() {
            let lines = section.slides();
            let chords: Vec<Vec<(u32, u32, String)>> = (0..lines.len())
                .map(|i| section.slide_chords(i).into_iter().map(|c| (c.line, c.column, plan.apply(&c.chord))).collect())
                .collect();
            let line_languages = section.slide_line_languages();
            let mut note = section.notes.as_deref().map(str::trim).unwrap_or("").to_string();
            if occurrence == 0 && !song.has_title_slide {
                if let Some(sn) = song_note {
                    note = if note.is_empty() { sn.to_string() } else { format!("{sn} — {note}") };
                }
            }
            groups.push((
                item.id.clone(),
                first_step,
                ConfidenceGroup {
                    key: format!("{}-{occurrence}", item.id),
                    code: section.code(),
                    color: css_color(section.color(), [1.0; 4]),
                    lines: lines.clone(),
                    chords: if chords.iter().all(Vec::is_empty) { Vec::new() } else { chords },
                    line_languages: if line_languages.iter().all(Vec::is_empty) { Vec::new() } else { line_languages },
                    note,
                    slide_notes: section.slide_notes.clone(),
                    ..plain("", Vec::new(), false)
                },
            ));
            first_step += lines.len();
        }
        if song.has_end_slide {
            let line = steps
                .get(first_step)
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .unwrap_or("(End of song)")
                .to_string();
            groups.push((
                item.id.clone(),
                first_step,
                ConfidenceGroup {
                    key: format!("{}-end", item.id),
                    code: "END".into(),
                    ..plain("END", vec![line], false)
                },
            ));
        }
    }
    groups
}

pub fn confidence_scene(config: &OutputConfig, program: &ProgramState, service: Option<&LiveService>, playback: Option<&PlaybackState>) -> ConfidenceScene {
    let groups = confidence_groups(service, config.confidence_chord_style);
    let step = program.active_step_index.unwrap_or(0) as usize;
    let active = program.active_item_id.as_ref().and_then(|id| {
        groups
            .iter()
            .position(|(item, start, g)| item == id && step >= *start && step < start + g.lines.len())
            .map(|index| (index, step - groups[index].1))
    });
    let item = active_item(program, service);
    let live = program.display == DisplayMode::Live;
    let shows_video = live && matches!(item.map(|i| &i.kind), Some(SessionItemKind::Video { options, .. }) if options.confidence);
    let image = match item.map(|i| &i.kind) {
        Some(SessionItemKind::Image { path, options }) if live && options.confidence && !path.is_empty() => {
            Some(MediaLayer { source: MediaSource::Image(path.clone()), fit: media_fit(options.fit, Fit::Contain) })
        }
        _ => None,
    };
    let capture = capture_on(item, program, true).filter(|_| live).map(|(key, fit)| MediaLayer { source: MediaSource::Video(key), fit });
    ConfidenceScene {
        groups: groups.into_iter().map(|(_, _, g)| g).collect(),
        active,
        size: config.confidence_size as f32,
        media: capture.or(image).or_else(|| shows_video.then(|| foreground_video(item, playback)).flatten().map(|key| MediaLayer { source: MediaSource::Video(key), fit: Fit::Contain })),
        transition_ms: config.confidence_transition as f32,
        style: confidence_style(config),
        stage: stage_overlay(program),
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

fn song_chord_plan(song: &protocol::LiveSong, style: ChordStyle) -> ChordPlan {
    let marks: Vec<String> = song.sections.iter().flat_map(|s| s.effective_chords()).map(|c| c.chord).collect();
    let capo = song.music.as_ref().and_then(|m| m.capo).unwrap_or(0);
    ChordPlan::new(style, song.source_key.as_deref(), song.key.as_deref(), capo, first_chord_of(marks.iter().map(String::as_str)))
}
