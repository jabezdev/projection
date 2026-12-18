use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use crossbeam::channel::{bounded, Receiver, RecvTimeoutError, Sender};
use speech::api::{transcription_request, transcription_text};
use speech::hearing::{Effect, Hearing};
use speech::segmenter::{Segmenter, SegmenterConfig};
use speech::settings::SpeechSettings;
use speech::wav::RATE;

use super::state::{state, Session};
use super::{ai, capture, effects, http, scene, server};

const CHUNKS: usize = 64;
const SEGMENTS: usize = 3;
const TRANSCRIBE_WAIT: Duration = Duration::from_secs(30);
const TRANSLATE_WAIT: Duration = Duration::from_secs(4);

pub async fn transcribe(settings: &SpeechSettings, samples: &[f32]) -> Result<String> {
    let upload = transcription_request(samples, &settings.stt_model, &settings.language, &settings.prompt());
    let reply = http::post(settings, settings.stt_url.trim(), &settings.stt_key, &upload.content_type, upload.body, TRANSCRIBE_WAIT).await?;
    transcription_text(&reply)
}

fn failed(app: &tauri::AppHandle, message: String) {
    log::warn!("Listening stopped: {message}");
    state(app).end();
    state(app).update(app, |s| {
        s.listening = false;
        s.starting = false;
        s.error = Some(message);
    });
}

fn offer(tx: &Sender<Vec<f32>>, rx: &Receiver<Vec<f32>>, segment: Vec<f32>) {
    if let Err(crossbeam::channel::TrySendError::Full(segment)) = tx.try_send(segment) {
        let _ = rx.try_recv();
        let _ = tx.try_send(segment);
    }
}

pub fn start(app: tauri::AppHandle) -> Result<(), String> {
    let settings = state(&app).settings();
    settings.allowed(&settings.stt_url)?;
    let stop = Arc::new(AtomicBool::new(false));
    if !state(&app).begin(Session { stop: stop.clone() }) {
        return Ok(());
    }
    state(&app).update(&app, |s| {
        s.starting = true;
        s.listening = false;
        s.error = None;
        s.heard.clear();
    });
    std::thread::Builder::new().name("speech".into()).spawn(move || run(app, settings, stop)).map_err(|e| e.to_string())?;
    Ok(())
}

fn run(app: tauri::AppHandle, settings: SpeechSettings, stop: Arc<AtomicBool>) {
    let server = match server::ensure(&settings, &stop) {
        Ok(server) => server,
        Err(e) => return failed(&app, e.to_string()),
    };
    let (audio_tx, audio_rx) = bounded::<Vec<f32>>(CHUNKS);
    let broken = Arc::new(AtomicBool::new(false));
    let microphone = {
        let (name, stop, broken) = (settings.microphone.clone(), stop.clone(), broken.clone());
        std::thread::Builder::new().name("microphone".into()).spawn(move || capture::run(&name, audio_tx, stop, broken))
    };
    let Ok(microphone) = microphone else { return failed(&app, "The microphone could not be started.".into()) };
    let (segment_tx, segment_rx) = bounded::<Vec<f32>>(SEGMENTS);
    let transcriber = {
        let (app, settings, stop, segment_rx) = (app.clone(), settings.clone(), stop.clone(), segment_rx.clone());
        std::thread::Builder::new().name("transcribe".into()).spawn(move || transcribe_loop(app, settings, stop, segment_rx))
    };
    state(&app).update(&app, |s| {
        s.starting = false;
        s.listening = true;
    });
    let mut segmenter = Segmenter::new(SegmenterConfig { max_ms: if settings.captions { 6_000 } else { 9_000 }, ..SegmenterConfig::default() });
    while !stop.load(Ordering::Acquire) && !broken.load(Ordering::Acquire) {
        match audio_rx.recv_timeout(Duration::from_millis(200)) {
            Ok(chunk) => segmenter.push(&chunk).into_iter().for_each(|segment| offer(&segment_tx, &segment_rx, segment)),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    stop.store(true, Ordering::Release);
    drop(segment_tx);
    if let Ok(Err(e)) = microphone.join() {
        return failed(&app, e.to_string());
    }
    if let Ok(transcriber) = transcriber {
        let _ = transcriber.join();
    }
    drop(server);
    state(&app).end();
    effects::apply(&app, Effect::Captions(String::new()));
    state(&app).update(&app, |s| {
        s.listening = false;
        s.starting = false;
        if broken.load(Ordering::Acquire) {
            s.error = Some("The microphone stopped working. Plug it back in and start listening again.".into());
        }
    });
}

fn transcribe_loop(app: tauri::AppHandle, settings: SpeechSettings, stop: Arc<AtomicBool>, segments: Receiver<Vec<f32>>) {
    let translating = settings.translator() && !settings.translate_to.is_empty();
    let mut hearing = Hearing::new(&settings, translating);
    let mut trouble: u32 = 0;
    loop {
        let now = crate::now_ms();
        match segments.recv_timeout(Duration::from_millis(250)) {
            Ok(segment) => {
                state(&app).update(&app, |s| s.error = None);
                let started = std::time::Instant::now();
                match tauri::async_runtime::block_on(transcribe(&settings, &segment)) {
                    Ok(text) => {
                        trouble = 0;
                        log::debug!("Heard {} letters in {:?} of audio, took {:?}", text.len(), Duration::from_secs_f32(segment.len() as f32 / RATE as f32), started.elapsed());
                        let heard: String = text.chars().rev().take(90).collect::<Vec<_>>().into_iter().rev().collect();
                        state(&app).update(&app, |s| s.heard = heard);
                        for effect in hearing.hear(&text, crate::now_ms(), &scene::current(&app)) {
                            if let Effect::Translate(line) = &effect {
                                let translated = tauri::async_runtime::block_on(tokio::time::timeout(TRANSLATE_WAIT, ai::translate_caption(&settings, line))).ok().and_then(Result::ok);
                                if let Some(next) = hearing.translated(translated, crate::now_ms()) {
                                    effects::apply(&app, next);
                                }
                            } else {
                                effects::apply(&app, effect);
                            }
                        }
                    }
                    Err(e) => {
                        trouble += 1;
                        log::warn!("Transcribing failed: {e:#}");
                        state(&app).update(&app, |s| s.error = Some(e.to_string()));
                        if trouble >= 4 {
                            return failed(&app, format!("{e} Listening was stopped; start it again once this is fixed."));
                        }
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                if let Some(effect) = hearing.tick(now) {
                    effects::apply(&app, effect);
                }
                if stop.load(Ordering::Acquire) {
                    break;
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    if let Some(effect) = hearing.reset() {
        effects::apply(&app, effect);
    }
}
