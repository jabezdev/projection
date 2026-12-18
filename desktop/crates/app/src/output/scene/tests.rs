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
    Section { id: id.into(), kind, number: Some(1), name: None, color: None, lyrics: lyrics.into() }
}

fn song_item(id: i64) -> SessionItem {
    let verse = section("v", SectionKind::Verse, "one\n\ntwo");
    let song = LiveSong { song_id: "s".into(), version_id: "v1".into(), sections: vec![verse.clone(), section("c", SectionKind::Chorus, "chorus"), verse], title: "Song".into(), credits: Default::default(), cues: Vec::new(), look: None };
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
fn lower_third_output_uses_its_look_drops_background_and_respects_layers_and_max_lines() {
    let config = OutputConfig::default();
    let lt = protocol::OutputDef::new("output-3", "Lower third", protocol::OutputKind::LowerThird);
    let fitter = crate::library::fit::Fitter::default();
    fitter.set_fonts(render_engine::Fonts::load());
    fitter.set_config(&config);
    let mut program = ProgramState {
        active_text: "Line one\nLine two\nLine three\nLine four".into(),
        background: Some(Background { kind: BackgroundKind::Image, path: "/bg.png".into() }),
        ..ProgramState::default()
    };
    let (scene, sub_steps) = output_main_scene(&config, &lt, (1920, 1080), Some(&fitter), &program, None, None, &[]);
    assert!(scene.background.is_none(), "lower third hides background");
    assert_eq!(scene.style, lyric_style(&config.with_changes(&config.look("lower-third").unwrap().changes)));
    assert_eq!(sub_steps, 2);
    assert_eq!(scene.text, "Line one\nLine two");

    program.output_sub_step = 1;
    let (second, _) = output_main_scene(&config, &lt, (1920, 1080), Some(&fitter), &program, None, None, &[]);
    assert_eq!(second.text, "Line three\nLine four");

    program.cleared.lower_third = true;
    let (cleared, _) = output_main_scene(&config, &lt, (1920, 1080), Some(&fitter), &program, None, None, &[]);
    assert!(cleared.text.is_empty());
}

#[test]
fn overlays_layer_gates_layered_graphics_independently_of_primary_graphics() {
    use protocol::model::Theme;
    let template = motion::presets::all().into_iter().next().expect("a preset");
    let themes = [Theme { id: "t".into(), name: "T".into(), motion: Some(template) }];
    let cue = protocol::MotionState { theme_id: Some("t".into()), cue_id: Some("c".into()), ..Default::default() };
    let mut program = ProgramState { motion: cue.clone(), layered: vec![cue], ..Default::default() };
    let config = OutputConfig::default();
    let out = protocol::OutputDef::new(protocol::MAIN_AUDIENCE, "Projection", protocol::OutputKind::Audience);
    let (full, _) = output_main_scene(&config, &out, (1920, 1080), None, &program, None, None, &themes);
    assert!(full.motion.is_some() && full.layered.len() == 1);

    program.cleared.overlays = true;
    let (no_overlays, _) = output_main_scene(&config, &out, (1920, 1080), None, &program, None, None, &themes);
    assert!(no_overlays.motion.is_some() && no_overlays.layered.is_empty());
}

#[test]
fn audience_messages_props_announcements_and_idle_logo_route_per_output() {
    use protocol::{
        ActiveAnnouncement, ActiveAudienceMessage, ActiveProp, MessagePosition, MessageSeverity, MessageStyle,
        OutputDef, OutputKind, OverlayTargets, OverlaysConfig, MAIN_AUDIENCE,
    };

    let mut overlays = OverlaysConfig::default();
    overlays.logo.show_when_idle = true;
    overlays.logo.standby_text = "Grace Church".into();
    overlays.logo.watermark_enabled = true;
    overlays.announcements[0].slides[0].image_path = Some("/media/welcome.png".into());

    let config = OutputConfig { logo_path: "/media/logo.png".into(), ..OutputConfig::default() };
    let main_out = OutputDef::new(MAIN_AUDIENCE, "Projection", OutputKind::Audience);
    let lt_out = OutputDef::new("output-3", "Lower third", OutputKind::LowerThird);
    let lobby_out = OutputDef::new("output-4", "Lobby TV", OutputKind::Audience);

    let mut program = ProgramState {
        audience_message: Some(ActiveAudienceMessage {
            id: "m1".into(),
            text: "Parent of child #42".into(),
            style: MessageStyle::Corner,
            position: MessagePosition::TopRight,
            severity: MessageSeverity::Notice,
            started_at_ms: 1_000,
            expires_at_ms: Some(46_000),
            ticker_passes: 0,
            ticker_speed: 120,
            targets: OverlayTargets::AudienceOnly,
        }),
        active_props: vec![
            ActiveProp { prop_id: "prop-clock".into(), locked: true, started_at_ms: 1_000, expires_at_ms: None },
            ActiveProp { prop_id: "prop-welcome-strap".into(), locked: false, started_at_ms: 1_000, expires_at_ms: None },
        ],
        announcements: vec![ActiveAnnouncement {
            loop_id: "loop-preservice".into(),
            slide_index: 0,
            slide_count: 3,
            playing: true,
            interval_ms: 8_000,
            slide_durations_ms: vec![],
            next_advance_at_ms: Some(9_000),
            shuffle: false,
            stop_on_cue: true,
            targets: OverlayTargets::Selected(vec!["output-4".into()]),
        }],
        ..ProgramState::default()
    };

    let (main_scene, _) = output_main_scene_with_overlays(&config, &overlays, &main_out, (1920, 1080), None, &program, None, None, &[]);
    assert_eq!(main_scene.display, render_engine::Display::Logo, "idle logo activates when nothing is cued");
    assert_eq!(main_scene.logo_style.standby_text, "Grace Church");
    assert_eq!(main_scene.audience_message.as_ref().unwrap().text, "Parent of child #42");
    assert!(main_scene.announcement.is_none(), "lobby-only announcement does not appear on Projection");
    assert_eq!(main_scene.props.len(), 2, "clock and welcome strap show on Projection");

    let (lt_scene, _) = output_main_scene_with_overlays(&config, &overlays, &lt_out, (1920, 1080), None, &program, None, None, &[]);
    assert!(lt_scene.audience_message.is_none(), "AudienceOnly nursery call never leaks onto livestream lower third");

    let (lobby_scene, _) = output_main_scene_with_overlays(&config, &overlays, &lobby_out, (1920, 1080), None, &program, None, None, &[]);
    assert_eq!(lobby_scene.announcement.as_ref().unwrap().title, "Welcome to Sunday Service");

    program.active_text = "Amazing Grace".into();
    program.cleared.overlays = true;
    let (cleared_main, _) = output_main_scene_with_overlays(&config, &overlays, &main_out, (1920, 1080), None, &program, None, None, &[]);
    assert!(cleared_main.props.iter().any(|p| p.id == "prop-clock"), "locked prop survives Clear Overlays");
    assert!(!cleared_main.props.iter().any(|p| p.id == "prop-welcome-strap"), "unlocked prop clears");
    assert!(cleared_main.props.iter().any(|p| p.id == "__watermark"), "watermark renders on live output");

    let mut plan = MediaPlan::default();
    extend_media_plan_for_overlays(&mut plan, &overlays, &program);
    assert!(plan.images.contains(&"/media/welcome.png".to_string()));
}
