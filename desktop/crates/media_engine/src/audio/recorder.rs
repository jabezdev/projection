use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use anyhow::Context;

use crate::ring::SampleRing;

use super::wav::CrashSafeWavWriter;

const RING_SECONDS: usize = 2;
const POLL_INTERVAL: Duration = Duration::from_millis(25);
const CHECKPOINT_INTERVAL: Duration = Duration::from_secs(2);

struct Shared {
    stop: AtomicBool,
    paused: AtomicBool,
    frames_written: AtomicU64,
    bytes_written: AtomicU64,
    level: AtomicU32,
    error: Mutex<Option<String>>,
}

pub struct AudioRecorder {
    shared: Arc<Shared>,
    rate: u32,
    source_label: String,
    writer_thread: Option<JoinHandle<()>>,
    input_thread: Option<JoinHandle<()>>,
    input_stop: Option<crossbeam::channel::Sender<()>>,
}

impl AudioRecorder {
    pub fn start_input(preferred_device: Option<&str>, path: &Path) -> anyhow::Result<Self> {
        use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
        let host = cpal::default_host();
        let device = match preferred_device.filter(|name| !name.is_empty()) {
            Some(wanted) => host
                .input_devices()
                .ok()
                .and_then(|mut list| list.find(|d| d.description().map(|desc| desc.name() == wanted).unwrap_or(false)))
                .or_else(|| host.default_input_device())
                .context("No audio input device available")?,
            None => host.default_input_device().context("No audio input device available")?,
        };
        let source_label = device.description().map(|d| d.name().to_string()).unwrap_or_else(|_| "Audio input".into());
        let supported = device.default_input_config()?;
        let config: cpal::StreamConfig = supported.config();
        let rate = config.sample_rate;
        let channels = config.channels.max(1);
        let ring = Arc::new(SampleRing::new((rate as usize) * usize::from(channels) * RING_SECONDS));
        let writer = CrashSafeWavWriter::create(path, rate, channels).with_context(|| format!("Creating {}", path.display()))?;
        let shared = Arc::new(Shared {
            stop: AtomicBool::new(false),
            paused: AtomicBool::new(false),
            frames_written: AtomicU64::new(0),
            bytes_written: AtomicU64::new(writer.total_bytes()),
            level: AtomicU32::new(0),
            error: Mutex::new(None),
        });

        let (ready_tx, ready_rx) = crossbeam::channel::bounded::<anyhow::Result<()>>(1);
        let (stop_tx, stop_rx) = crossbeam::channel::bounded::<()>(1);
        let preferred_owned = preferred_device.map(str::to_string);
        let input_ring = ring.clone();
        let input_shared = shared.clone();
        let input_thread = std::thread::Builder::new().name("audio-input".into()).spawn(move || {
            let open = || -> anyhow::Result<cpal::Stream> {
                let host = cpal::default_host();
                let device = match preferred_owned.as_deref().filter(|name| !name.is_empty()) {
                    Some(wanted) => host
                        .input_devices()
                        .ok()
                        .and_then(|mut list| list.find(|d| d.description().map(|desc| desc.name() == wanted).unwrap_or(false)))
                        .or_else(|| host.default_input_device())
                        .context("No audio input device available")?,
                    None => host.default_input_device().context("No audio input device available")?,
                };
                let supported = device.default_input_config()?;
                let config: cpal::StreamConfig = supported.config();
                let err_shared = input_shared.clone();
                let on_err = move |e: cpal::Error| {
                    log::error!("Audio input error: {e}");
                    *err_shared.error.lock().expect("recorder error poisoned") = Some(format!("Audio input error: {e}"));
                };
                let stream = match supported.sample_format() {
                    cpal::SampleFormat::F32 => device.build_input_stream(config, input_feeder::<f32>(input_ring.clone()), on_err, None)?,
                    cpal::SampleFormat::I16 => device.build_input_stream(config, input_feeder::<i16>(input_ring.clone()), on_err, None)?,
                    cpal::SampleFormat::U16 => device.build_input_stream(config, input_feeder::<u16>(input_ring.clone()), on_err, None)?,
                    other => anyhow::bail!("Unsupported audio input format {other:?}"),
                };
                stream.play()?;
                Ok(stream)
            };
            match open() {
                Ok(stream) => {
                    let _ = ready_tx.send(Ok(()));
                    let _ = stop_rx.recv();
                    drop(stream);
                }
                Err(e) => {
                    let _ = ready_tx.send(Err(e));
                }
            }
        })?;
        ready_rx.recv().context("Audio input thread exited")??;

        let writer_thread = spawn_writer(writer, ring, shared.clone())?;
        Ok(Self {
            shared,
            rate,
            source_label,
            writer_thread: Some(writer_thread),
            input_thread: Some(input_thread),
            input_stop: Some(stop_tx),
        })
    }

    pub fn start_program(ring: Arc<SampleRing>, rate: u32, channels: u16, path: &Path) -> anyhow::Result<Self> {
        let writer = CrashSafeWavWriter::create(path, rate, channels).with_context(|| format!("Creating {}", path.display()))?;
        let shared = Arc::new(Shared {
            stop: AtomicBool::new(false),
            paused: AtomicBool::new(false),
            frames_written: AtomicU64::new(0),
            bytes_written: AtomicU64::new(writer.total_bytes()),
            level: AtomicU32::new(0),
            error: Mutex::new(None),
        });
        let writer_thread = spawn_writer(writer, ring, shared.clone())?;
        Ok(Self {
            shared,
            rate,
            source_label: "PALTO program audio".into(),
            writer_thread: Some(writer_thread),
            input_thread: None,
            input_stop: None,
        })
    }

    pub fn set_paused(&self, paused: bool) {
        self.shared.paused.store(paused, Ordering::Release);
    }

    pub fn is_paused(&self) -> bool {
        self.shared.paused.load(Ordering::Acquire)
    }

    pub fn elapsed_ms(&self) -> u64 {
        let frames = self.shared.frames_written.load(Ordering::Acquire);
        (frames.saturating_mul(1000)) / u64::from(self.rate.max(1))
    }

    pub fn bytes_written(&self) -> u64 {
        self.shared.bytes_written.load(Ordering::Acquire)
    }

    pub fn take_level(&self) -> f32 {
        f32::from_bits(self.shared.level.swap(0, Ordering::AcqRel))
    }

    pub fn source_label(&self) -> &str {
        &self.source_label
    }

    pub fn error(&self) -> Option<String> {
        self.shared.error.lock().expect("recorder error poisoned").clone()
    }

    pub fn stop(mut self) -> u64 {
        self.shutdown_threads();
        self.bytes_written()
    }

    fn shutdown_threads(&mut self) {
        if let Some(tx) = self.input_stop.take() {
            let _ = tx.send(());
        }
        if let Some(thread) = self.input_thread.take() {
            let _ = thread.join();
        }
        self.shared.stop.store(true, Ordering::Release);
        if let Some(thread) = self.writer_thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for AudioRecorder {
    fn drop(&mut self) {
        self.shutdown_threads();
    }
}

fn input_feeder<T>(ring: Arc<SampleRing>) -> impl FnMut(&[T], &cpal::InputCallbackInfo) + Send + 'static
where
    T: cpal::Sample,
    f32: cpal::FromSample<T>,
{
    let mut converted = vec![0f32; 4096];
    move |data: &[T], _| {
        let mut offset = 0;
        while offset < data.len() {
            let count = (data.len() - offset).min(converted.len());
            for i in 0..count {
                converted[i] = cpal::FromSample::from_sample_(data[offset + i]);
            }
            let _ = ring.push(&converted[..count]);
            offset += count;
        }
    }
}

fn spawn_writer(mut writer: CrashSafeWavWriter, ring: Arc<SampleRing>, shared: Arc<Shared>) -> std::io::Result<JoinHandle<()>> {
    let channels = u64::from(writer.channels().max(1));
    std::thread::Builder::new().name("audio-recorder".into()).spawn(move || {
        let mut buf = vec![0f32; 8192];
        let mut last_checkpoint = Instant::now();
        let mut dirty = false;
        loop {
            let stopping = shared.stop.load(Ordering::Acquire);
            let read = ring.pop(&mut buf);
            if read > 0 {
                let slice = &buf[..read];
                let mut peak = 0f32;
                for &s in slice {
                    peak = peak.max(s.abs());
                }
                update_peak(&shared.level, peak);
                if !shared.paused.load(Ordering::Acquire) {
                    match writer.write_f32(slice) {
                        Ok(_) => {
                            shared.frames_written.fetch_add((read as u64) / channels, Ordering::AcqRel);
                            shared.bytes_written.store(writer.total_bytes(), Ordering::Release);
                            dirty = true;
                        }
                        Err(e) => {
                            *shared.error.lock().expect("recorder error poisoned") = Some(format!("Could not write recording: {e}"));
                            break;
                        }
                    }
                }
            }
            if dirty && last_checkpoint.elapsed() >= CHECKPOINT_INTERVAL {
                if let Err(e) = writer.checkpoint() {
                    *shared.error.lock().expect("recorder error poisoned") = Some(format!("Could not save recording header: {e}"));
                    break;
                }
                last_checkpoint = Instant::now();
                dirty = false;
            }
            if stopping && read == 0 {
                break;
            }
            if read < buf.len() {
                std::thread::sleep(POLL_INTERVAL);
            }
        }
        if let Ok(total) = writer.finalize() {
            shared.bytes_written.store(total, Ordering::Release);
        }
    })
}

fn update_peak(cell: &AtomicU32, value: f32) {
    let mut current = cell.load(Ordering::Relaxed);
    while value > f32::from_bits(current) {
        match cell.compare_exchange_weak(current, value.to_bits(), Ordering::AcqRel, Ordering::Relaxed) {
            Ok(_) => break,
            Err(next) => current = next,
        }
    }
}
