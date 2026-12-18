mod audio;
pub mod bench;
mod clock;
mod decoder;
mod frames;
pub mod hwaccel;
mod poster;
pub mod profile;
pub mod ring;
mod session;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub use audio::{
    audio_recoveries, describe_devices, list_input_devices, list_output_devices, opened_outputs, read_wav_duration_ms, route_frame,
    test_chime_samples, AudioBusKind, AudioChannelRoute, AudioDeviceInfo, AudioOutput, AudioRecorder, AudioRouter, BusConfig,
    CrashSafeWavWriter, DeviceFormat, Mixer, MixerLevels, OutputStatus, SessionAudio, INTERNAL_FORMAT,
};
pub use clock::now_us;
pub use decoder::{active_decoders, fit_within, Clip, MAX_FRAME, MAX_YUV_FRAME};
pub use frames::{FrameFormat, FrameStats, Plane, VideoFrame, YuvMatrix};
pub use poster::{poster, Poster};
pub use ring::SampleRing;
pub use session::{MediaSession, Phase, SessionOptions, SessionStatus};

const MAX_FADING_MUSIC: usize = 2;

pub struct MediaEngine {
    router: Mutex<AudioRouter>,
    foreground: Mutex<Option<(u64, Arc<MediaSession>)>>,
    music: Mutex<Option<(u64, Arc<MediaSession>)>>,
    fading_music: Mutex<Vec<Arc<MediaSession>>>,
    ambient: Mutex<HashMap<String, (Arc<MediaSession>, bool)>>,
    prepared: Mutex<Option<(String, Arc<MediaSession>)>>,
}

impl MediaEngine {
    pub fn new() -> Self {
        let audio = match AudioOutput::open_default() {
            Ok(output) => Some(output),
            Err(e) => {
                log::error!("No audio output; media will play silently: {e:#}");
                None
            }
        };
        Self::with_audio(audio)
    }

    pub fn with_audio(audio: Option<AudioOutput>) -> Self {
        Self {
            router: Mutex::new(AudioRouter::with_shared(audio)),
            foreground: Mutex::new(None),
            music: Mutex::new(None),
            fading_music: Mutex::new(Vec::new()),
            ambient: Mutex::default(),
            prepared: Mutex::default(),
        }
    }

    pub fn audio_unavailable(&self) -> bool {
        self.router.lock().expect("audio router poisoned").unavailable()
    }

    pub fn audio_format(&self) -> Option<DeviceFormat> {
        self.router.lock().expect("audio router poisoned").format_for(AudioBusKind::Video)
    }

    pub fn set_routing(&self, video: BusConfig, music: BusConfig) {
        let active_video = self.foreground.lock().expect("foreground poisoned").as_ref().and_then(|(_, s)| s.audio().cloned());
        let mut active_music: Vec<Arc<SessionAudio>> = Vec::new();
        if let Some(audio) = self.music.lock().expect("music poisoned").as_ref().and_then(|(_, s)| s.audio().cloned()) {
            active_music.push(audio);
        }
        for session in self.fading_music.lock().expect("fading music poisoned").iter() {
            if let Some(audio) = session.audio() {
                active_music.push(audio.clone());
            }
        }
        self.router.lock().expect("audio router poisoned").set_routing(video, music, active_video.as_ref(), &active_music);
    }

    pub fn routing_status(&self) -> (OutputStatus, OutputStatus) {
        self.router.lock().expect("audio router poisoned").status()
    }

    pub fn take_levels(&self) -> MixerLevels {
        self.router.lock().expect("audio router poisoned").take_levels()
    }

    pub fn play_test_chime(&self, bus: AudioBusKind) -> anyhow::Result<()> {
        self.router.lock().expect("audio router poisoned").play_test_chime(bus)
    }

    pub fn set_program_tap(&self, tap: Option<Arc<SampleRing>>) {
        self.router.lock().expect("audio router poisoned").set_tap(tap);
    }

    pub fn reap_fading(&self) {
        let mut fading = self.fading_music.lock().expect("fading music poisoned");
        let mut finished = Vec::new();
        fading.retain(|session| {
            let done = session.audio().is_none_or(|a| a.silent());
            if done {
                finished.push(session.clone());
            }
            !done
        });
        drop(fading);
        for session in finished {
            self.release_bus(AudioBusKind::Music, &session);
        }
    }

    pub fn prepare(&self, path: Option<&str>) {
        let mut prepared = self.prepared.lock().expect("prepared poisoned");
        if prepared.as_ref().map(|(p, _)| p.as_str()) == path {
            return;
        }
        if let Some((_, old)) = prepared.take() {
            old.close();
        }
        let Some(path) = path else { return };
        let feed = {
            let router = self.router.lock().expect("audio router poisoned");
            router.output_for(AudioBusKind::Video).map(|output| {
                let feed = Arc::new(SessionAudio::new(output.format.rate, output.format.channels));
                feed.set_bus(AudioBusKind::Video);
                feed.set_route(router.config_for(AudioBusKind::Video).channels);
                feed
            })
        };
        let options = SessionOptions { clip: Clip { start_us: 0, end_us: None, looping: false }, rate: 1.0, volume: 1.0, muted: false };
        match MediaSession::open(path, options, feed) {
            Ok(session) => *prepared = Some((path.to_string(), Arc::new(session))),
            Err(e) => log::warn!("Preparing {path}: {e:#}"),
        }
    }

    pub fn open(&self, id: u64, path: &str, options: SessionOptions) -> anyhow::Result<Arc<MediaSession>> {
        self.close_foreground();
        let ready = {
            let mut prepared = self.prepared.lock().expect("prepared poisoned");
            match prepared.take() {
                Some((prepared_path, session)) if prepared_path == path => Some(session),
                other => {
                    *prepared = other;
                    None
                }
            }
        };
        if let Some(session) = ready {
            session.configure(options, now_us());
            if let Some(feed) = session.audio() {
                let router = self.router.lock().expect("audio router poisoned");
                feed.set_bus(AudioBusKind::Video);
                feed.set_route(router.config_for(AudioBusKind::Video).channels);
                if let Some(output) = router.output_for(AudioBusKind::Video) {
                    output.attach(feed.clone());
                }
            }
            *self.foreground.lock().expect("foreground poisoned") = Some((id, session.clone()));
            return Ok(session);
        }
        let session = self.open_audible(AudioBusKind::Video, path, options, 0)?;
        *self.foreground.lock().expect("foreground poisoned") = Some((id, session.clone()));
        Ok(session)
    }

    pub fn open_music(&self, id: u64, path: &str, options: SessionOptions) -> anyhow::Result<Arc<MediaSession>> {
        self.open_music_with_fade(id, path, options, 0)
    }

    pub fn open_music_with_fade(&self, id: u64, path: &str, options: SessionOptions, fade_in_ms: u32) -> anyhow::Result<Arc<MediaSession>> {
        self.reap_fading();
        let previous = self.music.lock().expect("music poisoned").take();
        if let Some((_, session)) = previous {
            self.release_bus(AudioBusKind::Music, &session);
        }
        let session = self.open_audible(AudioBusKind::Music, path, options, fade_in_ms)?;
        *self.music.lock().expect("music poisoned") = Some((id, session.clone()));
        Ok(session)
    }

    fn open_audible(&self, bus: AudioBusKind, path: &str, options: SessionOptions, fade_in_ms: u32) -> anyhow::Result<Arc<MediaSession>> {
        let (output, route) = {
            let router = self.router.lock().expect("audio router poisoned");
            (router.output_for(bus), router.config_for(bus).channels)
        };
        let feed = output.as_ref().map(|output| {
            let feed = Arc::new(SessionAudio::new(output.format.rate, output.format.channels));
            feed.set_bus(bus);
            feed.set_route(route);
            feed
        });
        let session = MediaSession::open(path, options, feed.clone()).map(Arc::new)?;
        if let (Some(output), Some(feed)) = (&output, &feed) {
            if fade_in_ms > 0 {
                feed.set_fade_in(fade_in_ms);
            }
            output.attach(feed.clone());
        }
        Ok(session)
    }

    pub fn set_master(&self, gain: f32) {
        self.router.lock().expect("audio router poisoned").set_master(gain);
    }

    pub fn session(&self, id: u64) -> Option<Arc<MediaSession>> {
        [&self.foreground, &self.music].into_iter().find_map(|slot| match &*slot.lock().expect("media slot poisoned") {
            Some((current, session)) if *current == id => Some(session.clone()),
            _ => None,
        })
    }

    pub fn foreground(&self) -> Option<(u64, Arc<MediaSession>)> {
        self.foreground.lock().expect("foreground poisoned").clone()
    }

    pub fn close(&self, id: u64) {
        self.close_with_fade(id, 0);
    }

    pub fn close_with_fade(&self, id: u64, fade_ms: u32) {
        self.reap_fading();
        let fg = {
            let mut slot = self.foreground.lock().expect("foreground poisoned");
            match &*slot {
                Some((current, _)) if *current == id => slot.take().map(|(_, s)| s),
                _ => None,
            }
        };
        if let Some(session) = fg {
            self.release_bus(AudioBusKind::Video, &session);
        }
        let music = {
            let mut slot = self.music.lock().expect("music poisoned");
            match &*slot {
                Some((current, _)) if *current == id => slot.take().map(|(_, s)| s),
                _ => None,
            }
        };
        if let Some(session) = music {
            if fade_ms > 0 {
                let output = self.router.lock().expect("audio router poisoned").output_for(AudioBusKind::Music);
                if let (Some(output), Some(feed)) = (output, session.audio()) {
                    output.detach_with_fade(feed, fade_ms);
                    let mut fading = self.fading_music.lock().expect("fading music poisoned");
                    fading.push(session);
                    while fading.len() > MAX_FADING_MUSIC {
                        let oldest = fading.remove(0);
                        self.release_bus(AudioBusKind::Music, &oldest);
                    }
                    return;
                }
            }
            self.release_bus(AudioBusKind::Music, &session);
        }
    }

    fn close_foreground(&self) {
        let session = self.foreground.lock().expect("foreground poisoned").take();
        if let Some((_, session)) = session {
            self.release_bus(AudioBusKind::Video, &session);
        }
    }

    fn release_bus(&self, bus: AudioBusKind, session: &Arc<MediaSession>) {
        if let Some(feed) = session.audio() {
            if let Some(output) = self.router.lock().expect("audio router poisoned").output_for(bus) {
                output.detach(feed);
            }
        }
        session.close();
    }

    pub fn current_frame(&self, now_us: i64) -> Option<Arc<VideoFrame>> {
        let session = self.foreground().map(|(_, s)| s)?;
        session.current_frame(now_us)
    }

    pub fn set_ambient(&self, playing: &[String], prepared: &[String]) {
        let mut ambient = self.ambient.lock().expect("ambient poisoned");
        let closing: Vec<String> = ambient.keys().filter(|p| !playing.contains(p) && !prepared.contains(p)).cloned().collect();
        for path in closing {
            if let Some((session, _)) = ambient.remove(&path) {
                session.close();
            }
        }
        let now = now_us();
        for path in playing.iter().chain(prepared) {
            let play = playing.contains(path);
            if let Some((session, running)) = ambient.get_mut(path) {
                if *running != play {
                    if play {
                        session.play(now);
                    } else {
                        session.pause(now);
                    }
                    *running = play;
                }
                continue;
            }
            let options = SessionOptions {
                clip: Clip { start_us: 0, end_us: None, looping: true },
                rate: 1.0,
                volume: 0.0,
                muted: true,
            };
            match MediaSession::open(path, options, None) {
                Ok(session) => {
                    if play {
                        session.play(now);
                    }
                    ambient.insert(path.clone(), (Arc::new(session), play));
                }
                Err(e) => log::error!("Opening ambient video {path}: {e:#}"),
            }
        }
    }

    pub fn ambient_frame(&self, path: &str, now_us: i64) -> Option<Arc<VideoFrame>> {
        let session = self.ambient.lock().expect("ambient poisoned").get(path).map(|(s, _)| s.clone())?;
        session.current_frame(now_us)
    }

    pub fn shutdown(&self) {
        self.close_foreground();
        let music = self.music.lock().expect("music poisoned").take();
        if let Some((_, session)) = music {
            self.release_bus(AudioBusKind::Music, &session);
        }
        let fading: Vec<_> = self.fading_music.lock().expect("fading music poisoned").drain(..).collect();
        for session in fading {
            self.release_bus(AudioBusKind::Music, &session);
        }
        self.prepare(None);
        self.set_ambient(&[], &[]);
    }
}

impl Default for MediaEngine {
    fn default() -> Self {
        Self::new()
    }
}
