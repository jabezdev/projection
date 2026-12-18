use std::io::Write;
use std::process::{Command, Stdio};
use std::time::Duration;

use core_engine::EngineCommand;
use protocol::MediaAction;
use speech::tts::{announcement, linux, windows, Utterance};
use tauri::Manager;

use super::state::state;
use crate::AppState;

const MAX_LETTERS: usize = 1500;
const DUCK_DIVISOR: u8 = 4;

fn utterance(text: &str, voice: &str, rate: i32) -> Utterance {
    if cfg!(windows) { windows(text, voice, rate) } else { linux(text, voice, rate) }
}

fn ducked(app: &tauri::AppHandle) -> Option<(u64, u8, u8)> {
    let music = app.state::<AppState>().snapshot.read().ok()?.music.clone()?;
    if !music.running() {
        return None;
    }
    let low = music.volume / DUCK_DIVISOR;
    app.state::<AppState>().send(EngineCommand::Media { session_id: Some(music.session_id), action: MediaAction::SetVolume { volume: low } }).ok()?;
    Some((music.session_id, music.volume, low))
}

fn restore(app: &tauri::AppHandle, ducked: Option<(u64, u8, u8)>) {
    let Some((session, original, low)) = ducked else { return };
    let app_state = app.state::<AppState>();
    let unchanged = app_state.snapshot.read().ok().and_then(|s| s.music.clone()).is_some_and(|m| m.session_id == session && m.volume == low);
    if unchanged {
        let _ = app_state.send(EngineCommand::Media { session_id: Some(session), action: MediaAction::SetVolume { volume: original } });
    }
}

pub fn say(app: &tauri::AppHandle, text: &str) -> Result<(), String> {
    let text = announcement(text);
    if text.is_empty() {
        return Err("There is nothing to say.".into());
    }
    let settings = state(app).settings();
    stop(app);
    let spoken: String = text.chars().take(MAX_LETTERS).collect();
    let plan = utterance(&spoken, &settings.voice, settings.speech_rate);
    let mut child = Command::new(&plan.program)
        .args(&plan.args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| if cfg!(windows) { "Windows could not start its speech voice.".to_string() } else { "Install espeak-ng to have PALTO speak on this computer.".to_string() })?;
    if let Some(mut input) = child.stdin.take() {
        let _ = input.write_all(plan.input.as_bytes());
    }
    let quieted = if settings.duck_music { ducked(app) } else { None };
    *state(app).speaking.lock().map_err(|e| e.to_string())? = Some(child);
    state(app).update(app, |s| s.speaking = true);
    let handle = app.clone();
    std::thread::spawn(move || {
        let speech = state(&handle);
        loop {
            std::thread::sleep(Duration::from_millis(150));
            let Ok(mut slot) = speech.speaking.lock() else { break };
            match slot.as_mut().map(|c| c.try_wait()) {
                Some(Ok(None)) => continue,
                _ => {
                    slot.take();
                    break;
                }
            }
        }
        restore(&handle, quieted);
        let still = speech.speaking.lock().map(|s| s.is_some()).unwrap_or(false);
        if !still {
            speech.update(&handle, |s| s.speaking = false);
        }
    });
    Ok(())
}

pub fn stop(app: &tauri::AppHandle) {
    if let Some(mut child) = state(app).speaking.lock().ok().and_then(|mut s| s.take()) {
        let _ = child.kill();
        let _ = child.wait();
    }
}
