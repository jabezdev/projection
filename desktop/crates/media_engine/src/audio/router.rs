use std::sync::atomic::Ordering;
use std::sync::Arc;

use crate::ring::SampleRing;

use super::output::{AudioOutput, DeviceFormat};
use super::route::{test_chime_samples, AudioBusKind, BusConfig, MixerLevels, OutputStatus};
use super::SessionAudio;

pub struct AudioRouter {
    video_config: BusConfig,
    music_config: BusConfig,
    video_output: Option<Arc<AudioOutput>>,
    music_output: Option<Arc<AudioOutput>>,
    master: f32,
    tap: Option<Arc<SampleRing>>,
}

impl AudioRouter {
    pub fn with_shared(output: Option<AudioOutput>) -> Self {
        let shared = output.map(Arc::new);
        Self {
            video_config: BusConfig::default(),
            music_config: BusConfig::default(),
            video_output: shared.clone(),
            music_output: shared,
            master: 1.0,
            tap: None,
        }
    }

    pub fn output_for(&self, bus: AudioBusKind) -> Option<Arc<AudioOutput>> {
        match bus {
            AudioBusKind::Video | AudioBusKind::Aux => self.video_output.clone(),
            AudioBusKind::Music => self.music_output.clone(),
        }
    }

    pub fn config_for(&self, bus: AudioBusKind) -> &BusConfig {
        match bus {
            AudioBusKind::Video | AudioBusKind::Aux => &self.video_config,
            AudioBusKind::Music => &self.music_config,
        }
    }

    pub fn format_for(&self, bus: AudioBusKind) -> Option<DeviceFormat> {
        self.output_for(bus).map(|o| o.format)
    }

    pub fn unavailable(&self) -> bool {
        self.video_output.as_ref().is_some_and(|o| o.failed())
            || self.music_output.as_ref().is_some_and(|o| o.failed())
    }

    pub fn set_master(&mut self, gain: f32) {
        self.master = gain.clamp(0.0, 1.0);
        if let Some(output) = &self.video_output {
            output.set_master(self.master);
        }
        if let Some(output) = &self.music_output {
            output.set_master(self.master);
        }
    }

    pub fn set_tap(&mut self, tap: Option<Arc<SampleRing>>) {
        self.tap = tap.clone();
        if let Some(output) = &self.video_output {
            output.set_tap(tap.clone());
        }
        if let Some(output) = &self.music_output {
            let shared = self.video_output.as_ref().is_some_and(|v| Arc::ptr_eq(v, output));
            if !shared {
                output.set_tap(None);
            }
        }
    }

    pub fn set_routing(
        &mut self,
        video: BusConfig,
        music: BusConfig,
        active_video: Option<&Arc<SessionAudio>>,
        active_music: &[Arc<SessionAudio>],
    ) {
        let video_changed = self.video_config.device != video.device;
        let music_changed = self.music_config.device != music.device;
        self.video_config = video;
        self.music_config = music;

        if let Some(audio) = active_video {
            audio.set_route(self.video_config.channels);
        }
        for audio in active_music {
            audio.set_route(self.music_config.channels);
        }

        if !video_changed && !music_changed {
            return;
        }

        let old_video = self.video_output.clone();
        let old_music = self.music_output.clone();

        let next_video = if video_changed || self.video_output.is_none() {
            open_bus(&self.video_config.device, self.master)
        } else {
            self.video_output.clone()
        };

        let same_device = self.video_config.device == self.music_config.device;
        let next_music = if same_device {
            next_video.clone()
        } else if music_changed || self.music_output.is_none() || self.music_output.as_ref().zip(old_video.as_ref()).is_some_and(|(m, v)| Arc::ptr_eq(m, v)) {
            open_bus(&self.music_config.device, self.master)
        } else {
            self.music_output.clone()
        };

        if let Some(audio) = active_video {
            migrate_audio(&old_video, &next_video, audio);
        }
        for audio in active_music {
            migrate_audio(&old_music, &next_music, audio);
        }

        self.video_output = next_video;
        self.music_output = next_music;
        let tap = self.tap.clone();
        self.set_tap(tap);
    }

    pub fn status(&self) -> (OutputStatus, OutputStatus) {
        let video = self.video_output.as_ref().map(|o| o.status()).unwrap_or(OutputStatus { unavailable: true, ..OutputStatus::default() });
        let music = self.music_output.as_ref().map(|o| o.status()).unwrap_or(OutputStatus { unavailable: true, ..OutputStatus::default() });
        (video, music)
    }

    pub fn take_levels(&self) -> MixerLevels {
        let v = self.video_output.as_ref().map(|o| o.take_levels()).unwrap_or_default();
        let shared = self.video_output.as_ref().zip(self.music_output.as_ref()).is_some_and(|(a, b)| Arc::ptr_eq(a, b));
        if shared {
            return v;
        }
        let m = self.music_output.as_ref().map(|o| o.take_levels()).unwrap_or_default();
        MixerLevels {
            video: v.video.max(m.video),
            music: v.music.max(m.music),
            master: v.master.max(m.master),
        }
    }

    pub fn play_test_chime(&self, bus: AudioBusKind) -> anyhow::Result<()> {
        let output = self.output_for(bus).ok_or_else(|| anyhow::anyhow!("No audio output is available"))?;
        let route = self.config_for(bus).channels;
        let format = output.format;
        let samples = test_chime_samples(format.rate, format.channels);
        let audio = Arc::new(SessionAudio::new(format.rate, format.channels));
        audio.set_bus(bus);
        audio.set_route(route);
        audio.set_auto_leave(true);
        audio.set_gain(1.0);
        audio.ring.push(&samples);
        audio.drained.store(true, Ordering::Release);
        audio.set_running(true);
        output.attach(audio);
        Ok(())
    }
}

fn open_bus(device: &Option<String>, master: f32) -> Option<Arc<AudioOutput>> {
    match AudioOutput::open_device(device.clone()) {
        Ok(output) => {
            output.set_master(master);
            Some(Arc::new(output))
        }
        Err(e) => {
            log::error!("Opening audio device {device:?}: {e:#}");
            None
        }
    }
}

fn migrate_audio(old: &Option<Arc<AudioOutput>>, next: &Option<Arc<AudioOutput>>, audio: &Arc<SessionAudio>) {
    if let (Some(a), Some(b)) = (old, next) {
        if Arc::ptr_eq(a, b) {
            return;
        }
    }
    if let Some(old) = old {
        old.remove_now(audio);
    }
    if let Some(next) = next {
        next.attach(audio.clone());
    }
}
