use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use anyhow::Context;
use crossbeam::channel::{bounded, RecvTimeoutError, Sender};

use crate::ring::SampleRing;

use super::route::{AudioDeviceInfo, MixerLevels, OutputStatus};
use super::*;

pub const INTERNAL_FORMAT: DeviceFormat = DeviceFormat { rate: 48_000, channels: 2 };

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceFormat {
    pub rate: u32,
    pub channels: u16,
}

pub struct AudioOutput {
    pub format: DeviceFormat,
    slot: Slot,
    stop: Sender<()>,
    thread: Option<JoinHandle<()>>,
    failed: Arc<AtomicBool>,
    info: Arc<Mutex<OutputStatus>>,
}

pub(super) static OPENED_OUTPUTS: AtomicU64 = AtomicU64::new(0);
pub(super) static RECOVERIES: AtomicU64 = AtomicU64::new(0);

pub fn opened_outputs() -> u64 {
    OPENED_OUTPUTS.load(Ordering::Relaxed)
}

pub fn audio_recoveries() -> u64 {
    RECOVERIES.load(Ordering::Relaxed)
}

pub(super) const RECOVERY_POLL: Duration = Duration::from_millis(500);

pub(super) type Slot = Arc<Mixer>;

impl AudioOutput {
    pub fn open_default() -> anyhow::Result<Self> {
        Self::open_device(None)
    }

    pub fn open_device(preferred: Option<String>) -> anyhow::Result<Self> {
        let info = Arc::new(Mutex::new(OutputStatus::default()));
        let tracked = info.clone();
        let mut output = Self::supervise(move |slot, failed, session| {
            let (stream, format, status) = build_device_stream(slot, failed, preferred.as_deref(), session)?;
            *tracked.lock().expect("audio status poisoned") = status;
            Ok((stream, format))
        })?;
        output.info = info;
        Ok(output)
    }

    pub(super) fn supervise<S>(
        mut build: impl FnMut(Slot, Arc<AtomicBool>, Option<DeviceFormat>) -> anyhow::Result<(S, DeviceFormat)> + Send + 'static,
    ) -> anyhow::Result<Self> {
        let slot: Slot = Arc::default();
        let failed = Arc::new(AtomicBool::new(false));
        let (ready_tx, ready_rx) = bounded::<anyhow::Result<DeviceFormat>>(1);
        let (stop, stop_rx) = bounded::<()>(1);
        let thread = {
            let slot = slot.clone();
            let failed = failed.clone();
            std::thread::Builder::new().name("audio-output".into()).spawn(move || {
                let (stream, format) = match build(slot.clone(), failed.clone(), None) {
                    Ok(opened) => opened,
                    Err(e) => {
                        let _ = ready_tx.send(Err(e));
                        return;
                    }
                };
                let _ = ready_tx.send(Ok(format));
                let mut stream = Some(stream);
                let mut retrying = false;
                while let Err(RecvTimeoutError::Timeout) = stop_rx.recv_timeout(RECOVERY_POLL) {
                    if !failed.load(Ordering::Acquire) {
                        continue;
                    }
                    stream = None;
                    failed.store(false, Ordering::Release);
                    match build(slot.clone(), failed.clone(), Some(format)) {
                        Ok((replacement, _)) => {
                            stream = Some(replacement);
                            retrying = false;
                            RECOVERIES.fetch_add(1, Ordering::Relaxed);
                            log::info!("Audio output reopened");
                        }
                        Err(e) => {
                            failed.store(true, Ordering::Release);
                            if !retrying {
                                log::warn!("Audio output unavailable, retrying: {e:#}");
                                retrying = true;
                            }
                        }
                    }
                }
                drop(stream);
            })?
        };
        let format = ready_rx.recv().context("Audio output thread exited")??;
        OPENED_OUTPUTS.fetch_add(1, Ordering::Relaxed);
        log::info!("Audio output: {} Hz, {} channels", format.rate, format.channels);
        Ok(Self { format, slot, stop, thread: Some(thread), failed, info: Arc::default() })
    }

    pub fn attach(&self, audio: Arc<SessionAudio>) {
        self.slot.attach(audio);
    }

    pub fn detach(&self, audio: &Arc<SessionAudio>) {
        self.slot.detach(audio);
    }

    pub fn remove_now(&self, audio: &Arc<SessionAudio>) {
        self.slot.remove_now(audio);
    }

    pub fn detach_with_fade(&self, audio: &Arc<SessionAudio>, fade_ms: u32) {
        self.slot.detach_with_fade(audio, fade_ms);
    }

    pub fn set_master(&self, gain: f32) {
        self.slot.set_master(gain);
    }

    pub fn set_tap(&self, tap: Option<Arc<SampleRing>>) {
        self.slot.set_tap(tap);
    }

    pub fn take_levels(&self) -> MixerLevels {
        self.slot.take_levels()
    }

    pub fn status(&self) -> OutputStatus {
        let mut status = self.info.lock().expect("audio status poisoned").clone();
        status.unavailable = self.failed();
        if status.channels == 0 {
            status.channels = self.format.channels;
            status.rate = self.format.rate;
        }
        status
    }

    pub fn failed(&self) -> bool {
        self.failed.load(Ordering::Acquire)
    }
}

impl Drop for AudioOutput {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn device_name(device: &cpal::Device) -> String {
    use cpal::traits::DeviceTrait;
    device.description().map(|d| d.name().to_string()).unwrap_or_else(|_| "unnamed device".into())
}

fn pick_output_device(preferred: Option<&str>) -> anyhow::Result<(cpal::Device, bool)> {
    use cpal::traits::HostTrait;
    let host = cpal::default_host();
    if let Some(wanted) = preferred.filter(|name| !name.is_empty()) {
        if let Ok(mut devices) = host.output_devices() {
            if let Some(found) = devices.find(|device| device_name(device) == wanted) {
                return Ok((found, false));
            }
        }
        log::warn!("Audio output device '{wanted}' not found; falling back to system default");
        let default = host.default_output_device().context("No audio output device")?;
        return Ok((default, true));
    }
    let default = host.default_output_device().context("No audio output device")?;
    Ok((default, false))
}

fn build_device_stream(
    slot: Slot,
    failed: Arc<AtomicBool>,
    preferred: Option<&str>,
    session: Option<DeviceFormat>,
) -> anyhow::Result<(cpal::Stream, DeviceFormat, OutputStatus)> {
    use cpal::traits::{DeviceTrait, StreamTrait};
    let (device, fallback) = pick_output_device(preferred)?;
    let name = device_name(&device);
    let supported = device.default_output_config()?;
    let config: cpal::StreamConfig = supported.config();
    let device_format = DeviceFormat { rate: config.sample_rate, channels: config.channels };
    let session = session.unwrap_or(INTERNAL_FORMAT);
    if session.rate != device_format.rate {
        log::info!("Audio device '{name}' rate {} Hz differs from {} Hz; resampling", device_format.rate, session.rate);
    }
    let on_error = move |e: cpal::Error| match e.kind() {
        cpal::ErrorKind::Xrun | cpal::ErrorKind::RealtimeDenied => log::debug!("Audio output: {e}"),
        _ => {
            log::error!("Audio output error: {e}");
            failed.store(true, Ordering::Release);
        }
    };
    let stream = match supported.sample_format() {
        cpal::SampleFormat::F32 => device.build_output_stream(config, feeder::<f32>(slot, session, device_format), on_error, None)?,
        cpal::SampleFormat::I16 => device.build_output_stream(config, feeder::<i16>(slot, session, device_format), on_error, None)?,
        cpal::SampleFormat::U16 => device.build_output_stream(config, feeder::<u16>(slot, session, device_format), on_error, None)?,
        other => anyhow::bail!("Unsupported audio sample format {other:?}"),
    };
    stream.play()?;
    let status = OutputStatus {
        active_device: Some(name),
        channels: device_format.channels,
        rate: device_format.rate,
        fallback,
        unavailable: false,
    };
    Ok((stream, session, status))
}

pub fn describe_devices() -> (Option<String>, Vec<String>) {
    use cpal::traits::{DeviceTrait, HostTrait};
    let host = cpal::default_host();
    let default = host.default_output_device().map(|device| {
        let format = device.default_output_config().map(|c| format!("{} Hz, {} channels, {:?}", c.sample_rate(), c.channels(), c.sample_format()));
        format!("{} ({})", device_name(&device), format.unwrap_or_else(|e| e.to_string()))
    });
    let all = host.output_devices().map(|devices| devices.map(|d| device_name(&d)).collect()).unwrap_or_default();
    (default, all)
}

pub fn list_output_devices() -> Vec<AudioDeviceInfo> {
    use cpal::traits::{DeviceTrait, HostTrait};
    let host = cpal::default_host();
    let default_name = host.default_output_device().map(|d| device_name(&d));
    let mut seen = BTreeSet::new();
    let mut list = Vec::new();
    let Ok(devices) = host.output_devices() else { return list };
    for device in devices {
        let name = device_name(&device);
        if !seen.insert(name.clone()) {
            continue;
        }
        let Ok(config) = device.default_output_config() else { continue };
        let is_default = default_name.as_deref() == Some(name.as_str());
        list.push(AudioDeviceInfo {
            name,
            channels: config.channels(),
            rate: config.sample_rate(),
            is_default,
        });
    }
    list.sort_by(|a, b| b.is_default.cmp(&a.is_default).then_with(|| a.name.cmp(&b.name)));
    list
}

pub fn list_input_devices() -> Vec<AudioDeviceInfo> {
    use cpal::traits::{DeviceTrait, HostTrait};
    let host = cpal::default_host();
    let default_name = host.default_input_device().map(|d| device_name(&d));
    let mut seen = BTreeSet::new();
    let mut list = Vec::new();
    let Ok(devices) = host.input_devices() else { return list };
    for device in devices {
        let name = device_name(&device);
        if !seen.insert(name.clone()) {
            continue;
        }
        let Ok(config) = device.default_input_config() else { continue };
        let is_default = default_name.as_deref() == Some(name.as_str());
        list.push(AudioDeviceInfo {
            name,
            channels: config.channels(),
            rate: config.sample_rate(),
            is_default,
        });
    }
    list.sort_by(|a, b| b.is_default.cmp(&a.is_default).then_with(|| a.name.cmp(&b.name)));
    list
}
