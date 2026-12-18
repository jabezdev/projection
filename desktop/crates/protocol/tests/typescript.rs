use std::path::PathBuf;

use motion::{Ease, Effect, FieldDef, Keyframe, Layer as MotionLayer, LayerKind, MotionTemplate, Prop, TextAlign};
use protocol::model::{EmphasisCue, Theme, Author, AuthorRole, Change, Credits, Entry, ItemContent, MediaFile, MediaKind, Section, SectionKind, SectionPatch, Service, ServiceItem, ServiceTemplate, Song, SongItem, SongVersion};
use protocol::sync::{Conflict, Push, RecordKind, SyncState, SyncStatus};
use protocol::{
    AudioBus, AudioDeviceInfo, AudioLevels, AudioPlaylist, AudioPlaylistTrack, AudioRouting, AudioRoutingStatus, BusRoute, BusStatus, CaptureInput, ChannelRoute, MediaFit, PlaylistPlaybackState, RecordingConfig, RecordingEntry, RecordingMarker, RecordingSource, RecordingStatus, SlideSection,
    CaptureFit, Cleared, Layer, LiveCue, LiveService, LiveSong, MotionState, CaptureKind, CaptureOptions, CaptureSource, EngineCommand, EngineEvent, InputBinding, InputBindings, InputTrigger, MediaAction, MediaDirective, MidiMessage, MusicSource, OutputConfig, PlaybackKind,
    PlaybackPhase, PlaybackReport, PlaybackState, ProgramState, SessionItem, SessionItemKind, StageState, StageTimer, TimerAction, VideoOptions,
};
use serde::Serialize;

fn playback(kind: PlaybackKind) -> PlaybackState {
    PlaybackState {
        session_id: 7,
        generation: 2,
        item_id: "30".into(),
        path: "/media/clip.mp4".into(),
        kind,
        paused: false,
        suspended: false,
        phase: PlaybackPhase::Playing,
        position_ms: 1_500,
        duration_ms: Some(60_000),
        position_at_ms: 1_700_000_000_000,
        volume: 80,
        muted: false,
        silenced: false,
        rate_percent: 100,
        looping: true,
        start_ms: 0,
        end_ms: Some(30_000),
        confidence: true,
        error: None,
    }
}

fn item(id: i64, kind: SessionItemKind) -> SessionItem {
    SessionItem { id: id.to_string(), title: Some("Item".into()), kind, song: None, background: None }
}

fn section(id: &str, kind: SectionKind, lyrics: &str) -> Section {
    Section { id: id.into(), kind, number: Some(1), name: None, color: None, lyrics: lyrics.into() }
}

fn cue() -> EmphasisCue {
    EmphasisCue { id: "cue1".into(), theme_id: "theme1".into(), fields: [("line".to_string(), "HOLY".to_string())].into(), auto_out_ms: Some(4_000), section_id: Some("v1".into()), slide: 1, timing: Default::default() }
}

fn song() -> Song {
    let current = SongVersion { id: "ver1".into(), number: 1, sections: vec![section("v1", SectionKind::Verse, "Line one\n\nLine two"), Section { name: Some("Vamp".into()), color: Some("#123456".into()), number: None, ..section("x", SectionKind::Other, "Oh") }], arrangement: vec!["v1".into(), "x".into()], background: Some("med1".into()), cues: vec![cue()], look: None };
    let credits = Credits { authors: vec![Author { name: "John Newton".into(), role: Some(AuthorRole::Words) }, Author { name: "Anon".into(), role: None }], copyright: Some("Public Domain".into()), ccli: Some("22025".into()), publisher: None, year: Some(1779) };
    Song { id: "song1".into(), title: "Amazing Grace".into(), archived: false, credits, key: Some("G".into()), tags: vec!["hymn".into()], current }
}

fn service(options: VideoOptions) -> Service {
    let entry = |id: &str, section_id: Option<&str>, variation: SectionPatch| Entry { id: id.into(), section_id: section_id.map(Into::into), variation };
    let content = [
        ItemContent::Song(SongItem { song_id: "song1".into(), version_id: Some("ver1".into()), key: Some("A".into()), arrangement: Some(vec![
            entry("e1", Some("v1"), SectionPatch::default()),
            entry("e2", Some("v1"), SectionPatch { lyrics: Some("Softly".into()), ..Default::default() }),
            entry("e3", None, SectionPatch { kind: Some(SectionKind::Tag), number: Some(2), name: Some("End".into()), color: Some("#ffffff".into()), lyrics: Some("Amen".into()) }),
        ]), cues: Some(vec![EmphasisCue { auto_out_ms: None, section_id: None, slide: 0, ..cue() }]) }),
        ItemContent::Text { steps: vec!["Welcome".into()] },
        ItemContent::Media { media_id: "med1".into(), options },
        ItemContent::Presentation { media_id: Some("med2".into()), slides: vec!["/media/p1.png".into()], sections: vec![SlideSection { name: "Intro".into(), start: 0 }] },
        ItemContent::Capture {
            options: CaptureOptions::default(),
            source: Some(CaptureSource { kind: CaptureKind::Screen, id: "screen:1".into(), name: "Main".into() }),
            inputs: vec![CaptureInput { source: CaptureSource { kind: CaptureKind::Window, id: "window:Zoom".into(), name: "Zoom".into() }, options: CaptureOptions::default() }],
        },
        ItemContent::Scripture { reference: "John 3:16-17".into(), translation: "kjv".into(), parallel: Some("adb1905".into()), look: Some("lower-third".into()) },
        ItemContent::Header,
    ];
    let items = content.into_iter().enumerate().map(|(i, content)| ServiceItem { id: format!("item{i}"), title: Some("Item".into()), notes: Some("Note".into()), background: Some("shader:aurora".into()), content }).collect();
    Service { id: "svc1".into(), scheduled_at_ms: 1_795_000_000_000, title: "Sunday".into(), leader: Some("Ana".into()), notes: None, ended_at_ms: Some(1_795_000_100_000), items }
}

fn theme() -> Theme {
    let mut layer = MotionLayer::new("line", "Line", LayerKind::Text { field: "line".into(), font: "Geist".into(), size: 72.0, weight: 700, italic: false, color: Prop::Static([1.0, 1.0, 1.0, 1.0]), align: TextAlign::Center, line_height: 1.2, tracking: Prop::Static(0.0), box_width: Some(1600.0) });
    layer.transform.opacity = Prop::Animated(vec![Keyframe { t: 0.0, value: 0.0, ease: Ease::Linear }, Keyframe { t: 0.4, value: 1.0, ease: Ease::Bezier { out_x: 0.2, out_y: 0.0, in_x: 0.0, in_y: 1.0 } }]);
    layer.effects.push(Effect::Glow { radius: Prop::Static(12.0), intensity: Prop::Static(0.6), color: Prop::Static([1.0, 0.9, 0.5, 1.0]) });
    let motion = MotionTemplate { id: "m1".into(), name: "Fade up".into(), duration_in: 0.4, duration_out: 0.3, fields: vec![FieldDef { key: "line".into(), label: "Line".into(), default: "Lyric".into() }], layers: vec![layer], ..Default::default() };
    Theme { id: "theme1".into(), name: "Worship".into(), motion: Some(motion) }
}

fn sample(name: &str, ts_type: &str, value: impl Serialize) -> String {
    let json = serde_json::to_string_pretty(&value).expect("serializable sample");
    format!("export const {name} = {json} satisfies {ts_type};\n")
}

fn generated() -> String {
    let options = VideoOptions { confidence: true, looping: true, start_ms: 1_000, end_ms: Some(9_000), volume: 70, rate_percent: 125, fit: Some(MediaFit::Fill), advance_ms: Some(10_000) };
    let samples = [
        sample("videoPlayback", "PlaybackState", playback(PlaybackKind::Video)),
        sample("audioPlayback", "PlaybackState", playback(PlaybackKind::Audio)),
        sample(
            "directives",
            "MediaDirective[]",
            [
                MediaDirective::Open { playback: playback(PlaybackKind::Video) },
                MediaDirective::OpenFade { playback: playback(PlaybackKind::Audio), fade_ms: 3_000 },
                MediaDirective::Play { session_id: 7 },
                MediaDirective::Pause { session_id: 7 },
                MediaDirective::Seek { session_id: 7, generation: 3, position_ms: 4_000 },
                MediaDirective::Configure { playback: playback(PlaybackKind::Audio) },
                MediaDirective::Close { session_id: 7 },
                MediaDirective::CloseFade { session_id: 7, fade_ms: 3_000 },
            ],
        ),
        sample(
            "actions",
            "MediaAction[]",
            [
                MediaAction::Play,
                MediaAction::Pause,
                MediaAction::Stop,
                MediaAction::Seek { position_ms: 2_000 },
                MediaAction::SetMuted { muted: true },
                MediaAction::SetVolume { volume: 50 },
            ],
        ),
        sample(
            "mediaCommand",
            "{ type: 'media'; payload: { session_id: number; action: MediaAction } }",
            EngineCommand::Media { session_id: Some(7), action: MediaAction::Seek { position_ms: 2_000 } },
        ),
        sample(
            "report",
            "PlaybackReport",
            PlaybackReport { session_id: 7, generation: 3, phase: PlaybackPhase::Ended, position_ms: 9_000, duration_ms: None, error: Some("Decoder stopped".into()) },
        ),
        sample(
            "playbackEvent",
            "{ type: 'playback_changed'; payload: { playback: PlaybackState | null; revision: number } }",
            EngineEvent::PlaybackChanged { playback: Some(playback(PlaybackKind::Video)), revision: 12 },
        ),
        sample(
            "musicEvent",
            "{ type: 'music_changed'; payload: { music: PlaybackState | null; revision: number; playlist?: PlaylistPlaybackState | null } }",
            EngineEvent::MusicChanged {
                music: Some(playback(PlaybackKind::Audio)),
                revision: 4,
                playlist: Some(PlaylistPlaybackState {
                    playlist_id: "pl1".into(),
                    name: "Walk-in".into(),
                    tracks: vec![AudioPlaylistTrack { id: "t1".into(), title: "Track 1".into(), path: "/media/walk-in.mp3".into(), media_id: None }],
                    order: vec![0],
                    current_index: 0,
                    looping: true,
                    shuffle: false,
                    crossfade_ms: 4_000,
                }),
            },
        ),
        sample(
            "musicCommands",
            "MusicCommand[]",
            [
                EngineCommand::PlayMusic { source: MusicSource::Item { item_id: "item1".into() } },
                EngineCommand::PlayMusic { source: MusicSource::File { path: "/media/walk-in.mp3".into() } },
                EngineCommand::PlayMusicPlaylist {
                    playlist: AudioPlaylist {
                        id: "pl1".into(),
                        name: "Walk-in".into(),
                        tracks: vec![AudioPlaylistTrack { id: "t1".into(), title: "Track 1".into(), path: "/media/walk-in.mp3".into(), media_id: None }],
                        looping: true,
                        shuffle: false,
                        crossfade_ms: 4_000,
                    },
                    start_index: Some(0),
                },
                EngineCommand::NextMusicTrack,
                EngineCommand::PrevMusicTrack,
                EngineCommand::JumpMusicTrack { order_index: 0 },
                EngineCommand::UpdateMusicPlaylist { looping: Some(true), shuffle: Some(true), crossfade_ms: Some(4_000) },
                EngineCommand::CloseMusic,
            ],
        ),
        sample(
            "items",
            "SessionItem[]",
            [
                SessionItem { song: Some(LiveSong { song_id: "song1".into(), version_id: "ver1".into(), sections: song().current.sections, title: song().title, credits: song().credits, cues: vec![LiveCue { cue: cue(), steps: vec![1] }], look: None }), ..item(1, SessionItemKind::text(vec!["Line one".into()])) },
                item(2, SessionItemKind::Image { path: "/media/a.png".into(), options: options.clone() }),
                item(3, SessionItemKind::Video { path: "/media/b.mp4".into(), options: options.clone() }),
                item(4, SessionItemKind::Audio { path: "/media/c.mp3".into(), options }),
                item(5, SessionItemKind::Presentation { path: "/media/d.png".into(), slides: vec!["/media/d.png".into()], sections: vec![SlideSection { name: "Point 1".into(), start: 0 }] }),
                item(
                    6,
                    SessionItemKind::Capture {
                        source: CaptureSource { kind: CaptureKind::Window, id: "window:PowerPoint|Sermon".into(), name: "Sermon - PowerPoint".into() },
                        options: CaptureOptions { projection: true, confidence: true, projection_fit: CaptureFit::Fill, confidence_fit: CaptureFit::Fit },
                        inputs: vec![CaptureInput { source: CaptureSource { kind: CaptureKind::Screen, id: "screen:2".into(), name: "Laptop".into() }, options: CaptureOptions::default() }],
                    },
                ),
                item(7, SessionItemKind::Section {}),
                item(8, SessionItemKind::Text { steps: vec!["For God so loved".into()], parallel: vec!["Sapagka't".into()], captions: vec!["John 3:16 (KJV, ADB1905)".into()] }),
            ],
        ),
        sample(
            "stageCommands",
            "({ type: 'stage_timer'; payload: { action: TimerAction } } | { type: 'set_stage_message'; payload: { text: string } })[]",
            [
                EngineCommand::StageTimer { action: TimerAction::Start { duration_ms: 1_800_000 } },
                EngineCommand::StageTimer { action: TimerAction::Pause },
                EngineCommand::StageTimer { action: TimerAction::Resume },
                EngineCommand::StageTimer { action: TimerAction::Adjust { delta_ms: -60_000 } },
                EngineCommand::StageTimer { action: TimerAction::Clear },
                EngineCommand::SetStageMessage { text: "Wrap up".into() },
            ],
        ),
        sample(
            "layerCommands",
            "LayerCommand[]",
            [
                EngineCommand::ClearLayer { layer: Layer::Background },
                EngineCommand::ClearLayer { layer: Layer::Slide },
                EngineCommand::ClearLayer { layer: Layer::Audio },
                EngineCommand::ClearLayer { layer: Layer::Messages },
                EngineCommand::ClearLayer { layer: Layer::Graphics },
                EngineCommand::ClearAll,
                EngineCommand::RestoreClears,
                EngineCommand::SetFrozen { frozen: true },
            ],
        ),
        sample(
            "program",
            "ProgramState",
            ProgramState {
                active_item_id: Some("8".into()),
                active_step_index: Some(0),
                active_text: "For God so loved".into(),
                active_parallel: "Sapagka't".into(),
                active_caption: "John 3:16 (KJV, ADB1905)".into(),
                stage: StageState { message: "Wrap up".into(), timer: Some(StageTimer { duration_ms: 1_800_000, remaining_ms: 900_000, running_since_ms: Some(1_795_000_000_000) }) },
                cleared: Cleared { background: true, slide: false, audio: true, messages: false, graphics: false },
                frozen: true,
                can_restore: true,
                motion: MotionState { theme_id: Some("theme1".into()), cue_id: Some("cue1".into()), item_id: Some("8".into()), region: motion::Region::In, region_started_ms: 1_795_000_000_000, out_at_ms: Some(1_795_000_004_400), fields: [("line".to_string(), "HOLY".to_string())].into(), effects: None },
                ..ProgramState::default()
            },
        ),
        sample("theme", "Theme", theme()),
        sample(
            "motionCommands",
            "MotionCommand[]",
            [
                EngineCommand::SaveTheme { theme: theme() },
                EngineCommand::DeleteTheme { theme_id: "theme1".into() },
                EngineCommand::ShowEmphasis { item_id: "item1".into(), cue_id: "cue1".into() },
                EngineCommand::HideEmphasis,
            ],
        ),
        sample("song", "Song", song()),
        sample("media", "MediaFile[]", [
            MediaFile { id: "med1".into(), title: "Loop".into(), kind: MediaKind::Video, hash: None, path: Some("/media/loop.mp4".into()), tags: Vec::new(), defaults: None },
            MediaFile { id: "med2".into(), title: "Slides".into(), kind: MediaKind::Presentation, hash: Some("abc".into()), path: None, tags: Vec::new(), defaults: None },
        ]),
        sample("service", "Service", service(VideoOptions::default())),
        sample("serviceEvent", "{ type: 'service_changed'; payload: { service: LiveService | null; version: number } }", EngineEvent::ServiceChanged { service: Some(LiveService { service: service(VideoOptions::default()), items: vec![item(9, SessionItemKind::Section {})] }), version: 3 }),
        sample("outputConfig", "OutputConfig", OutputConfig::default()),
        sample("inputBindings", "InputBindings", {
            let mut map = InputBindings::default();
            map.bindings.push(InputBinding { trigger: InputTrigger::Midi { message: MidiMessage::Control, channel: 2, number: 64 }, action: protocol::InputAction::Stop });
            map.bindings.push(InputBinding { trigger: InputTrigger::StreamDeck { button: 3 }, action: protocol::InputAction::Logo });
            map.bindings.push(InputBinding { trigger: InputTrigger::Key { key: "k".into(), ctrl: true, alt: false, shift: true }, action: protocol::InputAction::Clear });
            map
        }),
        sample("templates", "ServiceTemplate[]", {
            let mut sunday = ServiceTemplate::sunday();
            sunday.parts[1].items.push(service(VideoOptions::default()).items[2].clone());
            vec![sunday]
        }),
        sample("syncStatus", "SyncStatus", SyncStatus { paired: true, deployment: Some("https://happy-cat-123.convex.cloud".into()), device_name: Some("Church PC".into()), offline: false, state: SyncState::Idle, last_synced_ms: Some(1_795_000_000_000), error: None, pending: 2, conflicts: 1, uploads: 3, downloads: 0, live_service: Some("svc1".into()) }),
        sample("conflicts", "Conflict[]", [Conflict {
            id: "c1".into(),
            kind: RecordKind::Service,
            record_id: "svc1".into(),
            title: "Sunday".into(),
            label: "Rename service".into(),
            mine: serde_json::json!("Sunday AM"),
            theirs: serde_json::json!("Sunday Service"),
            keep_mine: Push::Change { change: Change::Service { id: "svc1".into(), ops: vec![] }, versions: vec![], current: None },
            at_ms: 1_795_000_000_000,
        }]),
        sample("audioRouting", "AudioRouting", AudioRouting {
            video: BusRoute { device: None, channels: ChannelRoute::Stereo { first: 0 } },
            music: BusRoute { device: Some("USB Mixer".into()), channels: ChannelRoute::Stereo { first: 2 } },
        }),
        sample("audioRoutingStatus", "AudioRoutingStatus", AudioRoutingStatus {
            video: BusStatus { active_device: Some("HDMI".into()), channels: 2, rate: 48_000, fallback: false, unavailable: false },
            music: BusStatus { active_device: Some("USB Mixer".into()), channels: 4, rate: 48_000, fallback: false, unavailable: false },
        }),
        sample("audioDevices", "AudioDeviceInfo[]", [
            AudioDeviceInfo { name: "HDMI".into(), channels: 2, rate: 48_000, is_default: true },
        ]),
        sample("audioBuses", "AudioBus[]", [AudioBus::Video, AudioBus::Music]),
        sample("audioLevels", "AudioLevels", AudioLevels { video: 0.4, music: 0.25, master: 0.5 }),
        sample("recordingConfig", "RecordingConfig", RecordingConfig {
            source: RecordingSource::Input { device: Some("USB Mixer".into()) },
            folder: Some("/recordings".into()),
            auto_markers: true,
        }),
        sample("recordingStatus", "RecordingStatus", RecordingStatus {
            active: true,
            paused: false,
            elapsed_ms: 12_500,
            bytes_written: 2_400_000,
            level: 0.5,
            file_path: Some("/recordings/sunday.wav".into()),
            source_label: "USB Mixer".into(),
            markers: vec![RecordingMarker { at_ms: 5_000, label: "Message".into(), kind: "item".into() }],
            error: None,
        }),
        sample("recordingEntries", "RecordingEntry[]", [RecordingEntry {
            file_name: "sunday.wav".into(),
            path: "/recordings/sunday.wav".into(),
            bytes: 2_400_000,
            duration_ms: 12_500,
            modified_ms: 1_795_000_000_000,
            markers: vec![RecordingMarker { at_ms: 5_000, label: "Message".into(), kind: "item".into() }],
        }]),
    ];
    let mut text = String::from(
        "// Generated by `cargo test -p protocol --test typescript`; do not edit.\n\
         import type { AudioBus, AudioDeviceInfo, AudioLevels, AudioRouting, AudioRoutingStatus, PlaylistPlaybackState } from './audio';\n\
         import type { RecordingConfig, RecordingEntry, RecordingStatus } from './recording';\n\
         import type { MediaAction, MediaDirective, MusicCommand, PlaybackReport, PlaybackState } from './playback';\n\
         import type { Conflict, LiveService, MediaFile, Service, ServiceTemplate, SessionItem, Song, SyncStatus } from './models';\n\
         import type { OutputConfig } from '../output/outputState';\n\
         import type { InputBindings } from './input';\n\
         import type { MotionCommand, Theme } from './motion';\n\
         import type { LayerCommand, ProgramState, TimerAction } from './useEngine';\n\n",
    );
    for sample in samples {
        text.push_str(&sample);
    }
    text
}

#[test]
fn typescript_fixtures_match_the_wire_format() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../app/frontend/src/api/protocol.fixtures.ts");
    let expected = generated();
    if std::env::var_os("UPDATE_PROTOCOL_FIXTURES").is_some() {
        std::fs::write(&path, &expected).expect("write fixtures");
        return;
    }
    let current = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        current == expected,
        "{} is out of date with the protocol; regenerate it with UPDATE_PROTOCOL_FIXTURES=1 and fix any TypeScript type errors",
        path.display()
    );
}
