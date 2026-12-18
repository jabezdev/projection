use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use crossbeam::channel::Sender;
use speech::resample::Resampler;

pub fn microphones() -> Vec<String> {
    let host = cpal::default_host();
    host.input_devices().map(|devices| devices.filter_map(|d| d.description().ok().map(|d| d.name().to_string())).collect()).unwrap_or_default()
}

fn pick(name: &str) -> Result<cpal::Device> {
    let host = cpal::default_host();
    if !name.trim().is_empty() {
        let found = host.input_devices()?.find(|d| d.description().is_ok_and(|d| d.name() == name));
        if let Some(device) = found {
            return Ok(device);
        }
        log::warn!("Microphone {name} was not found; using the default one");
    }
    host.default_input_device().context("No microphone was found. Plug one in or choose another in Settings, Speech and AI.")
}

fn sender<T: cpal::SizedSample + Send + 'static>(channels: usize, rate: u32, tx: Sender<Vec<f32>>, convert: fn(T) -> f32) -> impl FnMut(&[T], &cpal::InputCallbackInfo) + Send + 'static {
    let mut resampler = Resampler::new(rate);
    let mut scratch: Vec<f32> = Vec::new();
    move |data, _| {
        scratch.clear();
        scratch.extend(data.iter().map(|s| convert(*s)));
        let chunk = resampler.push(&scratch, channels);
        if !chunk.is_empty() {
            let _ = tx.try_send(chunk);
        }
    }
}

pub fn run(name: &str, tx: Sender<Vec<f32>>, stop: Arc<AtomicBool>, failed: Arc<AtomicBool>) -> Result<()> {
    let device = pick(name)?;
    let supported = device.default_input_config().map_err(|e| anyhow!("The microphone cannot be used: {e}"))?;
    let config: cpal::StreamConfig = supported.config();
    let (channels, rate) = (config.channels as usize, config.sample_rate);
    let on_error = move |e: cpal::Error| {
        log::error!("Microphone error: {e}");
        failed.store(true, Ordering::Release);
    };
    let stream = match supported.sample_format() {
        cpal::SampleFormat::F32 => device.build_input_stream(config, sender::<f32>(channels, rate, tx, |s| s), on_error, None)?,
        cpal::SampleFormat::I16 => device.build_input_stream(config, sender::<i16>(channels, rate, tx, |s| s as f32 / 32768.0), on_error, None)?,
        cpal::SampleFormat::U16 => device.build_input_stream(config, sender::<u16>(channels, rate, tx, |s| (s as f32 - 32768.0) / 32768.0), on_error, None)?,
        other => return Err(anyhow!("The microphone uses a sample format PALTO cannot read ({other:?})")),
    };
    stream.play()?;
    while !stop.load(Ordering::Acquire) {
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}
