use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use core_engine::MediaBackend;
use media_engine::{now_us, AudioBusKind, AudioChannelRoute, BusConfig, Clip, FrameFormat, MediaEngine, OutputStatus, Phase, SessionOptions, VideoFrame, YuvMatrix};
use protocol::{AudioBus, AudioLevels, AudioRouting, AudioRoutingStatus, BusRoute, BusStatus, ChannelRoute, MediaDirective, PlaybackKind, PlaybackPhase, PlaybackReport, PlaybackState};
use render_engine::{FramePixels, PixelFrame, VideoFrames, VideoKey, YuvLayout, YuvPixels};

use crate::engine_host::EngineHandle;

const REPORT_INTERVAL: Duration = Duration::from_millis(200);
const REPORT_POLL: Duration = Duration::from_millis(50);
const TELEMETRY_INTERVAL: Duration = Duration::from_secs(5);

#[derive(Clone, Copy)]
struct Tracked {
    session_id: u64,
    generation: u64,
}

type Slots = [Option<Tracked>; 2];
const FOREGROUND: usize = 0;
const MUSIC: usize = 1;

fn slot(playback: &PlaybackState) -> usize {
    if playback.kind == PlaybackKind::Audio { MUSIC } else { FOREGROUND }
}

pub struct NativeMedia {
    engine: Arc<MediaEngine>,
    tracked: Arc<Mutex<Slots>>,
    running: Arc<AtomicBool>,
    reporter: Mutex<Option<JoinHandle<()>>>,
}

impl NativeMedia {
    pub fn start(reports: EngineHandle) -> anyhow::Result<Arc<Self>> {
        let engine = Arc::new(MediaEngine::new());
        let tracked: Arc<Mutex<Slots>> = Arc::default();
        let running = Arc::new(AtomicBool::new(true));
        let reporter = {
            let (engine, tracked, running) = (engine.clone(), tracked.clone(), running.clone());
            std::thread::Builder::new()
                .name("media-reporter".into())
                .spawn(move || report_loop(&engine, &tracked, &running, &reports))?
        };
        Ok(Arc::new(Self { engine, tracked, running, reporter: Mutex::new(Some(reporter)) }))
    }

    pub fn frames(self: &Arc<Self>, captures: Arc<crate::capture::Captures>) -> Arc<dyn VideoFrames> {
        Arc::new(MediaFrames(self.engine.clone(), captures))
    }

    pub fn set_ambient(&self, playing: &[String], prepared: &[String]) {
        self.engine.set_ambient(playing, prepared);
    }

    pub fn prepare(&self, path: Option<&str>) {
        self.engine.prepare(path);
    }

    pub fn set_master(&self, volume: u8) {
        self.engine.set_master(f32::from(volume.min(100)) / 100.0);
    }

    pub fn set_routing(&self, routing: &AudioRouting) {
        self.engine.set_routing(to_bus_config(&routing.video), to_bus_config(&routing.music));
    }

    pub fn routing_status(&self) -> AudioRoutingStatus {
        let (video, music) = self.engine.routing_status();
        AudioRoutingStatus { video: to_bus_status(video), music: to_bus_status(music) }
    }

    pub fn take_levels(&self) -> AudioLevels {
        let levels = self.engine.take_levels();
        AudioLevels { video: levels.video, music: levels.music, master: levels.master }
    }

    pub fn play_test_chime(&self, bus: AudioBus) -> anyhow::Result<()> {
        let kind = match bus {
            AudioBus::Video => AudioBusKind::Video,
            AudioBus::Music => AudioBusKind::Music,
        };
        self.engine.play_test_chime(kind)
    }

    pub fn set_program_tap(&self, tap: Option<Arc<media_engine::SampleRing>>) {
        self.engine.set_program_tap(tap);
    }

    pub fn shutdown(&self) {
        self.running.store(false, Ordering::Release);
        if let Some(thread) = self.reporter.lock().expect("reporter poisoned").take() {
            let _ = thread.join();
        }
        self.engine.shutdown();
    }
}

fn report_loop(engine: &MediaEngine, tracked: &Mutex<Slots>, running: &AtomicBool, reports: &EngineHandle) {
    let mut last: [Option<(u64, u64, PlaybackPhase, Instant)>; 2] = [None; 2];
    let mut telemetry_at = Instant::now();
    let mut profile_at = Instant::now();
    while running.load(Ordering::Acquire) {
        std::thread::sleep(REPORT_POLL);
        engine.reap_fading();
        if profile_at.elapsed() >= TELEMETRY_INTERVAL {
            profile_at = Instant::now();
            log_profile();
        }
        let targets = *tracked.lock().expect("tracked session poisoned");
        let telemetry = telemetry_at.elapsed() >= TELEMETRY_INTERVAL;
        if telemetry {
            telemetry_at = Instant::now();
        }
        for (target, last) in targets.iter().zip(last.iter_mut()) {
            let Some(target) = *target else { continue };
            let Some(session) = engine.session(target.session_id) else { continue };
            report_session(engine, target, &session.status(now_us()), last, telemetry, reports);
        }
    }
}

fn report_session(
    engine: &MediaEngine,
    target: Tracked,
    status: &media_engine::SessionStatus,
    last: &mut Option<(u64, u64, PlaybackPhase, Instant)>,
    telemetry: bool,
    reports: &EngineHandle,
) {
    if telemetry {
        log::info!(
            "media: session {} {:?} at {:.2}s; decoders {}, audio outputs {} (reopened {}), frames presented {} late {}, audio underruns {}",
            target.session_id,
            status.phase,
            status.position_us as f64 / 1e6,
            media_engine::active_decoders(),
            media_engine::opened_outputs(),
            media_engine::audio_recoveries(),
            status.frames.presented,
            status.frames.dropped_late,
            status.audio_underruns,
        );
    }
    let phase = match status.phase {
        Phase::Preparing => PlaybackPhase::Preparing,
        Phase::Ready => PlaybackPhase::Ready,
        Phase::Playing => PlaybackPhase::Playing,
        Phase::Paused => PlaybackPhase::Paused,
        Phase::Ended => PlaybackPhase::Ended,
        Phase::Failed => PlaybackPhase::Failed,
    };
    let changed = last.is_none_or(|(id, generation, previous, _)| {
        id != target.session_id || generation != target.generation || previous != phase
    });
    if !changed && last.is_some_and(|(.., at)| at.elapsed() < REPORT_INTERVAL) {
        return;
    }
    reports.report(PlaybackReport {
        session_id: target.session_id,
        generation: target.generation,
        phase,
        position_ms: (status.position_us.max(0) / 1000) as u64,
        duration_ms: status.duration_us.map(|d| (d / 1000) as u64),
        error: status.error.clone().or_else(|| {
            engine.audio_unavailable().then(|| "The audio output device is unavailable; reconnecting…".to_string())
        }),
    });
    *last = Some((target.session_id, target.generation, phase, Instant::now()));
}

fn log_profile() {
    let [decode, transfer, convert] = media_engine::profile::take();
    let render = render_engine::profile::take();
    let busy = [decode, transfer, convert].iter().any(|s| s.count > 0) || render.upload.count > 0 || render.draw.iter().any(|s| s.count > 0);
    if busy {
        log::info!(
            "profile: decode {decode}; transfer {transfer}; convert {convert}; upload {}; projection draw {} gpu {}; confidence draw {} gpu {}",
            render.upload, render.draw[0], render.gpu[0], render.draw[1], render.gpu[1],
        );
    }
}

pub struct NativeMediaBackend {
    pub media: Arc<NativeMedia>,
}

impl NativeMediaBackend {
    fn track(&self, index: usize, session_id: u64, generation: u64) {
        self.media.tracked.lock().expect("tracked session poisoned")[index] = Some(Tracked { session_id, generation });
    }

    fn slot_of(&self, session_id: u64) -> Option<usize> {
        self.media.tracked.lock().expect("tracked session poisoned").iter().position(|t| t.is_some_and(|t| t.session_id == session_id))
    }
}

fn to_channel_route(route: ChannelRoute) -> AudioChannelRoute {
    match route {
        ChannelRoute::Stereo { first } => AudioChannelRoute::Stereo { first },
        ChannelRoute::Mono { channel } => AudioChannelRoute::Mono { channel },
        ChannelRoute::MonoSum => AudioChannelRoute::MonoSum,
    }
}

fn to_bus_config(route: &BusRoute) -> BusConfig {
    BusConfig {
        device: route.device.clone().filter(|d| !d.trim().is_empty()),
        channels: to_channel_route(route.channels),
    }
}

fn to_bus_status(status: OutputStatus) -> BusStatus {
    BusStatus {
        active_device: status.active_device,
        channels: status.channels,
        rate: status.rate,
        fallback: status.fallback,
        unavailable: status.unavailable,
    }
}

fn options(playback: &PlaybackState) -> SessionOptions {
    SessionOptions {
        clip: Clip {
            start_us: playback.start_ms as i64 * 1000,
            end_us: playback.end_ms.map(|end| end as i64 * 1000),
            looping: playback.looping,
        },
        rate: f64::from(playback.rate_percent) / 100.0,
        volume: f32::from(playback.volume) / 100.0,
        muted: playback.muted || playback.silenced,
    }
}

impl MediaBackend for NativeMediaBackend {
    fn send(&mut self, directive: MediaDirective) {
        let media = &self.media.engine;
        let now = now_us();
        match directive {
            MediaDirective::Open { playback } => self.open_session(playback, 0, now),
            MediaDirective::OpenFade { playback, fade_ms } => self.open_session(playback, fade_ms, now),
            MediaDirective::Play { session_id } => {
                if let Some(session) = media.session(session_id) {
                    session.play(now);
                }
            }
            MediaDirective::Pause { session_id } => {
                if let Some(session) = media.session(session_id) {
                    session.pause(now);
                }
            }
            MediaDirective::Seek { session_id, generation, position_ms } => {
                if let Some(session) = media.session(session_id) {
                    session.seek(position_ms as i64 * 1000, now);
                    if let Some(index) = self.slot_of(session_id) {
                        self.track(index, session_id, generation);
                    }
                }
            }
            MediaDirective::Configure { playback } => {
                if let Some(session) = media.session(playback.session_id) {
                    session.configure(options(&playback), now);
                }
            }
            MediaDirective::Close { session_id } => self.close_session(session_id, 0),
            MediaDirective::CloseFade { session_id, fade_ms } => self.close_session(session_id, fade_ms),
        }
    }
}

impl NativeMediaBackend {
    fn open_session(&self, playback: PlaybackState, fade_ms: u32, now: i64) {
        let media = &self.media.engine;
        let index = slot(&playback);
        self.track(index, playback.session_id, playback.generation);
        let opened = if index == MUSIC {
            media.open_music_with_fade(playback.session_id, &playback.path, options(&playback), fade_ms)
        } else {
            media.open(playback.session_id, &playback.path, options(&playback))
        };
        match opened {
            Ok(session) if playback.running() => session.play(now),
            Ok(_) => {}
            Err(e) => log::error!("Opening {}: {e:#}", playback.path),
        }
    }

    fn close_session(&self, session_id: u64, fade_ms: u32) {
        let mut tracked = self.media.tracked.lock().expect("tracked session poisoned");
        for slot in tracked.iter_mut().filter(|t| t.is_some_and(|t| t.session_id == session_id)) {
            *slot = None;
        }
        drop(tracked);
        self.media.engine.close_with_fade(session_id, fade_ms);
    }
}

struct MediaFrames(Arc<MediaEngine>, Arc<crate::capture::Captures>);

struct Frame(Arc<VideoFrame>);

impl PixelFrame for Frame {
    fn id(&self) -> u64 {
        self.0.id
    }
    fn size(&self) -> (u32, u32) {
        (self.0.width, self.0.height)
    }
    fn pixels(&self) -> FramePixels<'_> {
        let frame = &self.0;
        let layout = match frame.format {
            FrameFormat::Rgba => {
                let (data, stride) = frame.plane(0);
                return FramePixels::Rgba { data, stride };
            }
            FrameFormat::I420 => YuvLayout::I420,
            FrameFormat::Nv12 => YuvLayout::Nv12,
        };
        let plane = |i: usize| if i < frame.format.planes() { frame.plane(i) } else { (&[][..], 0) };
        FramePixels::Yuv(YuvPixels {
            layout,
            planes: [plane(0), plane(1), plane(2)],
            matrix: match frame.matrix {
                YuvMatrix::Bt601 => render_engine::YuvMatrix::Bt601,
                YuvMatrix::Bt709 => render_engine::YuvMatrix::Bt709,
                YuvMatrix::Bt2020 => render_engine::YuvMatrix::Bt2020,
            },
            full_range: frame.full_range,
        })
    }
}

impl VideoFrames for MediaFrames {
    fn frame(&self, key: &VideoKey) -> Option<Arc<dyn PixelFrame>> {
        let frame = match key {
            VideoKey::Session(id) => self.0.session(*id)?.current_frame(now_us()),
            VideoKey::Ambient(path) => self.0.ambient_frame(path, now_us()),
            VideoKey::Shader(_) => None,
            VideoKey::Capture(id) => return self.1.frame(id),
        };
        frame.map(|frame| Arc::new(Frame(frame)) as Arc<dyn PixelFrame>)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::PlaybackKind;

    fn playback(session_id: u64, kind: PlaybackKind) -> PlaybackState {
        PlaybackState {
            session_id,
            generation: 0,
            item_id: "1".into(),
            path: "/nonexistent/media".into(),
            kind,
            paused: true,
            suspended: false,
            phase: PlaybackPhase::Preparing,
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
    fn reports_follow_the_video_and_music_sessions_until_they_close() {
        let media = Arc::new(NativeMedia {
            engine: Arc::new(MediaEngine::with_audio(None)),
            tracked: Arc::default(),
            running: Arc::new(AtomicBool::new(false)),
            reporter: Mutex::new(None),
        });
        let mut backend = NativeMediaBackend { media: media.clone() };
        backend.send(MediaDirective::Open { playback: playback(1, PlaybackKind::Video) });
        backend.send(MediaDirective::Open { playback: playback(2, PlaybackKind::Audio) });
        let tracked = |index: usize| media.tracked.lock().unwrap()[index].map(|t| t.session_id);
        assert_eq!((tracked(FOREGROUND), tracked(MUSIC)), (Some(1), Some(2)));
        backend.send(MediaDirective::Play { session_id: 2 });
        backend.send(MediaDirective::Close { session_id: 2 });
        assert_eq!((tracked(FOREGROUND), tracked(MUSIC)), (Some(1), None));
    }
}
