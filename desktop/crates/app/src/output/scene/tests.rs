use protocol::{
    BackgroundFit, BackgroundKind, DisplayMode, OutputConfig, PlaybackState, ProgramState, LiveService,
    SessionItem, SessionItemKind,
};
use render_engine::{
    MediaLayer, MediaSource, ShaderSpec, TransitionKind, VideoKey,
};

use super::*;

use protocol::model::{Section, SectionKind, Service};
use protocol::{Background, LiveSong, PlaybackKind, PlaybackPhase, VideoOptions};

fn project(items: Vec<SessionItem>) -> LiveService {
    LiveService { service: Service { id: "1".into(), scheduled_at_ms: 0, title: "Service".into(), leader: None, notes: None, ended_at_ms: None, items: Vec::new() }, items }
}

fn section(id: &str, kind: SectionKind, lyrics: &str) -> Section {
    Section { id: id.into(), kind, number: Some(1), lyrics: lyrics.into(), ..Default::default() }
}

fn song_item(id: i64) -> SessionItem {
    let verse = section("v", SectionKind::Verse, "one\n\ntwo");
    let song = LiveSong { song_id: "s".into(), version_id: "v1".into(), sections: vec![verse.clone(), section("c", SectionKind::Chorus, "chorus"), verse], title: "Song".into(), ..Default::default() };
    SessionItem {
        id: id.to_string(),
        title: Some("Song".into()),
        kind: SessionItemKind::text(vec!["one".into(), "two".into(), "chorus".into(), "one".into(), "two".into()]),
        song: Some(song),
        background: None,
        }
}

fn video_item(id: i64, confidence: bool) -> SessionItem {
    SessionItem {
        id: id.to_string(),
        title: None,
        kind: SessionItemKind::Video { path: "/v/clip.mp4".into(), options: VideoOptions { confidence, ..Default::default() } },
        song: None,
        background: None,
        }
}

fn playback(session_id: u64, item_id: i64) -> PlaybackState {
    let item_id = item_id.to_string();
    PlaybackState {
        session_id,
        generation: 0,
        item_id,
        path: "/v/clip.mp4".into(),
        kind: PlaybackKind::Video,
        paused: false,
        suspended: false,
        phase: PlaybackPhase::Playing,
        position_ms: 0,
        duration_ms: None,
        position_at_ms: 0,
        volume: 100,
        muted: false,
        silenced: false,
        rate_percent: 100,
        looping: false,
        start_ms: 0,
        end_ms: None,
        confidence: false,
        error: None,
    }
}

#[test]
fn repeated_parts_are_separate_groups_and_the_active_line_follows_the_step() {
    let project = project(vec![song_item(1), video_item(2, false)]);
    let program = ProgramState { active_item_id: Some("1".into()), active_step_index: Some(3), ..Default::default() };
    let scene = confidence_scene(&OutputConfig::default(), &program, Some(&project), None);
    let codes: Vec<_> = scene.groups.iter().map(|g| g.code.as_str()).collect();
    assert_eq!(codes, ["V1", "C1", "V1", "Video"]);
    assert_eq!(scene.active, Some((2, 0)), "step 3 is the second verse occurrence");
    assert_eq!(scene.groups[3].lines, ["Video"]);
    assert!(scene.groups[3].media && !scene.groups[0].media);
    assert!(scene.groups[..3].iter().all(|g| g.item == "1"));
}

#[test]
fn plain_text_items_are_one_group_of_their_steps() {
    let legacy = SessionItem {
        id: "5".into(),
        title: Some("Old".into()),
        kind: SessionItemKind::text(vec!["first".into(), "second".into()]),
        song: None,
        background: None,
        };
    let project = project(vec![legacy]);
    let program = ProgramState { active_item_id: Some("5".into()), active_step_index: Some(1), ..Default::default() };
    let scene = confidence_scene(&OutputConfig::default(), &program, Some(&project), None);
    assert_eq!(scene.groups.len(), 1);
    assert_eq!(scene.groups[0].code, "Text");
    assert_eq!(scene.groups[0].lines, ["first", "second"]);
    assert_eq!(scene.active, Some((0, 1)));
}

#[test]
fn song_video_backgrounds_loop_ambient_and_cover() {
    let project = project(vec![song_item(1)]);
    let program = ProgramState {
        active_item_id: Some("1".into()),
        background: Some(Background { kind: BackgroundKind::Video, path: "/bg/loop.mp4".into() }),
        ..Default::default()
    };
    let config = OutputConfig { background_fit: BackgroundFit::Contain, ..Default::default() };
    let scene = main_scene(&config, &program, Some(&project), None, &[]);
    let background = scene.background.clone().unwrap();
    assert_eq!(background.source, MediaSource::Video(VideoKey::Ambient("/bg/loop.mp4".into())));
    assert_eq!(background.fit, render_engine::Fit::Cover);
    assert_eq!(ambient_videos(&scene), ["/bg/loop.mp4"]);
}

#[test]
fn a_video_item_uses_its_foreground_session_on_both_outputs_when_enabled() {
    let project = project(vec![video_item(2, true)]);
    let mut program = ProgramState {
        active_item_id: Some("2".into()),
        background: Some(Background { kind: BackgroundKind::Video, path: "/v/clip.mp4".into() }),
        ..Default::default()
    };
    let playback = playback(7, 2);
    let main = main_scene(&OutputConfig::default(), &program, Some(&project), Some(&playback), &[]);
    assert_eq!(main.background.unwrap().source, MediaSource::Video(VideoKey::Session(7)));
    let confidence = confidence_scene(&OutputConfig::default(), &program, Some(&project), Some(&playback));
    assert_eq!(confidence.media.map(|m| m.source), Some(MediaSource::Video(VideoKey::Session(7))));
    program.display = DisplayMode::Black;
    assert_eq!(confidence_scene(&OutputConfig::default(), &program, Some(&project), Some(&playback)).media, None);
}

#[test]
fn logo_videos_play_only_while_the_logo_is_up() {
    let config = OutputConfig { logo_path: "/logo/spin.mov".into(), ..Default::default() };
    let mut program = ProgramState::default();
    assert!(ambient_videos(&main_scene(&config, &program, None, None, &[])).is_empty());
    program.display = DisplayMode::Logo;
    assert_eq!(ambient_videos(&main_scene(&config, &program, None, None, &[])), ["/logo/spin.mov"]);
}

#[test]
fn shader_backgrounds_use_the_configured_colors() {
    let project = project(vec![song_item(1)]);
    let program = ProgramState {
        active_item_id: Some("1".into()),
        background: Some(Background { kind: BackgroundKind::Shader, path: "shader:aurora".into() }),
        ..Default::default()
    };
    let config = OutputConfig { shader_color_b: "#ff0000".into(), ..Default::default() };
    let scene = main_scene(&config, &program, Some(&project), None, &[]);
    let MediaSource::Video(VideoKey::Shader(spec)) = scene.background.clone().unwrap().source else { panic!("a shader background") };
    let spec = ShaderSpec::parse(&spec).unwrap();
    assert_eq!((spec.preset.as_str(), spec.color_b), ("aurora", [1.0, 0.0, 0.0, 1.0]));
    assert!(ambient_videos(&scene).is_empty(), "shaders decode nothing");
}

#[test]
fn effects_and_transitions_follow_the_settings() {
    let config = OutputConfig { text_outline: true, outline_width: 4.0, text_shadow: false, transition_kind: protocol::TransitionKind::Slide, ..Default::default() };
    let style = lyric_style(&config);
    assert_eq!(style.outline.map(|o| o.size), Some(4.0));
    assert!(style.shadow.is_none() && style.glow.is_none());
    assert_eq!(transition(&config).kind, TransitionKind::Slide);
    let defaults = lyric_style(&OutputConfig::default());
    assert!(defaults.shadow.is_none() && defaults.outline.is_none() && defaults.glow.is_none(), "effects start off");
}

fn image_item(id: i64, path: &str) -> SessionItem {
    SessionItem { id: id.to_string(), title: None, kind: SessionItemKind::Image { path: path.into(), options: Default::default() }, song: None, background: None }
}

#[test]
fn the_cues_either_side_are_prepared() {
    let mut song = song_item(2);
    song.background = Some("/bg/next-loop.mp4".into());
    let slides = SessionItem { id: "4".into(), title: None, kind: SessionItemKind::Presentation { path: "/s/1.png".into(), slides: vec!["/s/1.png".into(), "/s/2.png".into(), "/s/3.png".into()], sections: vec![] }, song: None, background: None };
    let project = project(vec![image_item(1, "/i/before.png"), video_item(3, false), song, slides]);
    let config = OutputConfig { logo_path: "/logo/spin.mov".into(), ..Default::default() };

    let program = ProgramState { active_item_id: Some("3".into()), ..Default::default() };
    let main = main_scene(&config, &program, Some(&project), None, &[]);
    let plan = media_plan(&config, &main, &program, Some(&project), None);
    assert_eq!(plan.images, ["/i/before.png"]);
    assert_eq!(plan.prepared_ambient, ["/logo/spin.mov", "/bg/next-loop.mp4"]);
    assert_eq!(plan.foreground, None);

    let program = ProgramState { active_item_id: Some("1".into()), ..Default::default() };
    let plan = media_plan(&config, &main_scene(&config, &program, Some(&project), None, &[]), &program, Some(&project), None);
    assert_eq!(plan.foreground.as_deref(), Some("/v/clip.mp4"));

    let program = ProgramState { active_item_id: Some("4".into()), active_step_index: Some(1), ..Default::default() };
    let plan = media_plan(&config, &main_scene(&config, &program, Some(&project), None, &[]), &program, Some(&project), None);
    assert!(plan.images.contains(&"/s/1.png".to_string()) && plan.images.contains(&"/s/3.png".to_string()), "{:?}", plan.images);
}

#[test]
fn a_playing_logo_loop_is_not_also_prepared() {
    let config = OutputConfig { logo_path: "/logo/spin.mov".into(), ..Default::default() };
    let program = ProgramState { display: DisplayMode::Logo, ..Default::default() };
    let main = main_scene(&config, &program, None, None, &[]);
    let plan = media_plan(&config, &main, &program, None, None);
    assert_eq!(plan.ambient, ["/logo/spin.mov"]);
    assert!(plan.prepared_ambient.is_empty());
}

#[test]
fn box_opacity_applies_to_the_box_color() {
    let config = OutputConfig { box_color: "#102030".into(), box_opacity: 50.0, ..Default::default() };
    let style = lyric_style(&config);
    assert!((style.box_color[3] - 0.5).abs() < 1e-6);
    assert!((style.box_color[0] - 16.0 / 255.0).abs() < 1e-6);
}

#[test]
fn a_capture_shows_on_the_screens_it_is_routed_to() {
    use protocol::{CaptureFit, CaptureKind, CaptureOptions, CaptureSource};
    let source = CaptureSource { kind: CaptureKind::Window, id: "window:app|Slides".into(), name: "Slides".into() };
    let capture = |options: CaptureOptions| SessionItem { id: "9".into(), title: None, kind: SessionItemKind::Capture { source: source.clone(), options, inputs: vec![] }, song: None, background: None };
    let config = OutputConfig::default();
    let song_bg = Background { kind: BackgroundKind::Image, path: "/bg.png".into() };
    let program = ProgramState { active_item_id: Some("9".into()), background: Some(song_bg), ..ProgramState::default() };
    let key = VideoKey::Capture(source.id.clone());

    let both = project(vec![capture(CaptureOptions { projection: true, confidence: true, projection_fit: CaptureFit::Fit, confidence_fit: CaptureFit::Fill })]);
    let main = main_scene(&config, &program, Some(&both), None, &[]);
    assert_eq!(main.background, Some(MediaLayer { source: MediaSource::Video(key.clone()), fit: render_engine::Fit::Contain }));
    let confidence = confidence_scene(&config, &program, Some(&both), None);
    assert_eq!(confidence.media.clone(), Some(MediaLayer { source: MediaSource::Video(key.clone()), fit: render_engine::Fit::Cover }));
    let plan = media_plan(&config, &main, &program, Some(&both), None);
    assert_eq!(plan.captures, vec![source.clone()]);

    let confidence_only = project(vec![capture(CaptureOptions { projection: false, confidence: true, ..CaptureOptions::default() })]);
    let main = main_scene(&config, &program, Some(&confidence_only), None, &[]);
    assert_eq!(main.background.unwrap().source, MediaSource::Image("/bg.png".into()), "the projection keeps the song background");
    let black = ProgramState { display: DisplayMode::Black, ..program.clone() };
    assert_eq!(confidence_scene(&config, &black, Some(&confidence_only), None).media, None, "the teleprompter returns when not live");
}

#[test]
fn cleared_layers_drop_out_of_the_scenes() {
    let project = project(vec![song_item(1)]);
    let mut program = ProgramState {
        active_item_id: Some("1".into()),
        active_step_index: Some(0),
        active_text: "one".into(),
        background: Some(Background { kind: BackgroundKind::Image, path: "/bg.png".into() }),
        stage: protocol::StageState { message: "Wrap up".into(), timer: None },
        ..Default::default()
    };
    let config = OutputConfig::default();
    program.cleared.slide = true;
    let main = main_scene(&config, &program, Some(&project), None, &[]);
    assert_eq!((main.text.as_str(), main.background.is_some()), ("", true));
    program.cleared = protocol::Cleared { background: true, ..Default::default() };
    let main = main_scene(&config, &program, Some(&project), None, &[]);
    assert_eq!((main.text.as_str(), main.background.is_some()), ("one", false));
    assert_eq!(stage_overlay(&program).message, "Wrap up");
    program.cleared.messages = true;
    assert_eq!(stage_overlay(&program).message, "");
}

#[test]
fn clearing_the_words_hides_a_presentation_slide() {
    let slides = SessionItem { id: "1".into(), title: None, kind: SessionItemKind::Presentation { path: "/p/1.png".into(), slides: vec!["/p/1.png".into()], sections: vec![] }, song: None, background: None };
    let project = project(vec![slides]);
    let mut program = ProgramState { active_item_id: Some("1".into()), active_step_index: Some(0), background: Some(Background { kind: BackgroundKind::Image, path: "/p/1.png".into() }), ..Default::default() };
    program.cleared.background = true;
    assert!(main_scene(&OutputConfig::default(), &program, Some(&project), None, &[]).background.is_some());
    program.cleared = protocol::Cleared { slide: true, ..Default::default() };
    assert!(main_scene(&OutputConfig::default(), &program, Some(&project), None, &[]).background.is_none());
}

#[test]
fn a_freeze_holds_the_pictures_but_lets_stage_messages_through() {
    let project = project(vec![song_item(1)]);
    let config = OutputConfig::default();
    let at = |step: u32, text: &str| ProgramState { active_item_id: Some("1".into()), active_step_index: Some(step), active_text: text.into(), ..Default::default() };
    let scenes = |program: &ProgramState| (main_scene(&config, program, Some(&project), None, &[]), confidence_scene(&config, program, Some(&project), None));
    let mut held = None;
    let shown = |held: &mut Option<_>, program: &ProgramState| {
        let (main, confidence) = scenes(program);
        let (main, confidence) = hold(held, program, main, confidence);
        (main.text, confidence.active, confidence.stage.message)
    };
    let frozen = ProgramState { frozen: true, ..at(0, "one") };
    assert_eq!(shown(&mut held, &frozen).0, "one");
    let moved = ProgramState { frozen: true, stage: protocol::StageState { message: "Wrap up".into(), timer: None }, ..at(1, "two") };
    let (text, active, message) = shown(&mut held, &moved);
    assert_eq!((text.as_str(), active, message.as_str()), ("one", Some((0, 0)), "Wrap up"));
    let released = ProgramState { frozen: false, ..moved };
    assert_eq!(shown(&mut held, &released).0, "two");
    assert!(held.is_none());
}

#[test]
fn an_emphasis_graphic_shows_only_while_its_layer_and_the_live_picture_are_up() {
    use protocol::model::Theme;
    let template = motion::presets::all().into_iter().next().expect("a preset");
    let themes = [Theme { id: "t".into(), name: "T".into(), motion: Some(template) }];
    let motion = protocol::MotionState { theme_id: Some("t".into()), cue_id: Some("c".into()), out_at_ms: Some(9), ..Default::default() };
    let mut program = ProgramState { motion, ..Default::default() };
    let config = OutputConfig::default();
    let shown = |program: &ProgramState| main_scene(&config, program, None, None, &themes).motion.map(|m| m.out_at_ms);
    assert_eq!(shown(&program), Some(Some(9)));
    program.cleared.graphics = true;
    assert_eq!(shown(&program), None);
    program.cleared.graphics = false;
    for display in [DisplayMode::Black, DisplayMode::Logo] {
        program.display = display;
        assert_eq!(shown(&program), None);
    }
    program.display = DisplayMode::Clear;
    assert!(shown(&program).is_some());
}

#[test]
fn a_bible_passage_on_air_uses_its_look() {
    use protocol::model::{ItemContent, ServiceItem};
    let scripture = |id: &str, look: Option<&str>| ServiceItem { id: id.into(), title: None, notes: None, background: None, content: ItemContent::Scripture { reference: "John 3:16".into(), translation: "kjv".into(), parallel: None, look: look.map(Into::into) } };
    let text = |id: &str| SessionItem { id: id.into(), title: None, kind: SessionItemKind::text(vec!["For God so loved".into()]), song: None, background: None };
    let mut live = project(vec![text("a"), text("b")]);
    live.service.items = vec![scripture("a", Some("bible-clean-white")), scripture("b", None)];
    let config = OutputConfig::default();
    let on = |id: &str| main_scene(&config, &ProgramState { active_item_id: Some(id.into()), active_text: "For God so loved".into(), ..ProgramState::default() }, Some(&live), None, &[]);
    assert_eq!(on("a").style, lyric_style(&config.with_bible_look(Some("bible-clean-white"))));
    assert_eq!(on("b").style, lyric_style(&config));
    assert_ne!(on("a").style, on("b").style);
}

#[test]
fn confidence_groups_include_title_end_chords_notes_and_media_plan_preloads_section_backgrounds() {
    use protocol::model::ChordMark;
    let mut v1 = section("v1", SectionKind::Verse, "Amazing grace\nSublime gracia");
    v1.chords = vec![ChordMark { slide: 0, line: 0, column: 8, chord: "G".into() }];
    v1.line_languages = vec!["en".into(), "es".into()];
    v1.notes = Some("Acoustic".into());
    v1.slide_notes = vec!["Softly".into()];
    let song = LiveSong {
        song_id: "s".into(),
        version_id: "v1".into(),
        sections: vec![v1],
        title: "Amazing Grace".into(),
        notes: Some("Capo 2".into()),
        step_backgrounds: vec![None, Some("/media/verse.mp4".into()), None],
        has_title_slide: true,
        has_end_slide: true,
        ..Default::default()
    };
    let item = SessionItem {
        id: "1".into(),
        title: Some("Amazing Grace".into()),
        kind: SessionItemKind::Text {
            steps: vec!["Amazing Grace".into(), "Amazing grace\nSublime gracia".into(), String::new()],
            parallel: Vec::new(),
            captions: Vec::new(),
            line_languages: vec![Vec::new(), vec!["en".into(), "es".into()], Vec::new()],
        },
        song: Some(song),
        background: None,
    };
    let live = project(vec![item]);
    let groups = confidence_groups(Some(&live), Default::default());
    assert_eq!(groups.iter().map(|(_, start, g)| (*start, g.code.as_str())).collect::<Vec<_>>(), [(0, "TTL"), (1, "V1"), (2, "END")]);
    assert_eq!(groups[0].2.note, "Capo 2");
    assert_eq!(groups[1].2.note, "Acoustic");
    assert_eq!(groups[1].2.slide_notes, ["Softly"]);
    assert_eq!(groups[1].2.chords, vec![vec![(0, 8, "G".into())]]);
    assert_eq!(groups[2].2.lines, ["(End of song)"]);

    let program = ProgramState { active_item_id: Some("1".into()), active_step_index: Some(0), ..ProgramState::default() };
    let config = OutputConfig::default();
    let main = main_scene(&config, &program, Some(&live), None, &[]);
    let plan = media_plan(&config, &main, &program, Some(&live), None);
    assert!(plan.prepared_ambient.contains(&"/media/verse.mp4".to_string()));
}

#[test]
fn confidence_chords_follow_the_service_key_capo_and_style() {
    use protocol::model::{ChordMark, ChordStyle, SongMusic};
    let mut v1 = section("v1", SectionKind::Verse, "Amazing grace how sweet");
    v1.chords = vec![
        ChordMark { slide: 0, line: 0, column: 0, chord: "G".into() },
        ChordMark { slide: 0, line: 0, column: 8, chord: "Em".into() },
    ];
    let song = LiveSong {
        song_id: "s".into(),
        version_id: "v1".into(),
        sections: vec![v1],
        key: Some("A".into()),
        source_key: Some("G".into()),
        music: Some(SongMusic { capo: Some(2), ..Default::default() }),
        ..Default::default()
    };
    let item = SessionItem {
        id: "1".into(),
        title: None,
        kind: SessionItemKind::Text { steps: vec!["Amazing grace how sweet".into()], parallel: Vec::new(), captions: Vec::new(), line_languages: Vec::new() },
        song: Some(song),
        background: None,
    };
    let live = project(vec![item]);
    let chords = |style| confidence_groups(Some(&live), style)[0].2.chords[0].iter().map(|c| c.2.clone()).collect::<Vec<_>>();
    assert_eq!(chords(ChordStyle::Letters), ["A", "F#m"]);
    assert_eq!(chords(ChordStyle::Shapes), ["G", "Em"]);
    assert_eq!(chords(ChordStyle::Nashville), ["1", "6m"]);
}
