use std::sync::atomic::Ordering;
use std::time::Duration;

use core_engine::EngineCommand;
use protocol::model::{new_id, Section, Song, SongVersion};
use protocol::{InputAction, TimerAction};
use serde::Serialize;
use speech::models::{Model, MODELS};
use speech::plan::{describe, slash, validate, Step};
use speech::settings::SpeechSettings;
use speech::translate::{lines_of, rebuild};
use tauri::Manager;

use super::state::{state, SpeechState, Status};
use super::{ai, capture, downloads, listen, server, speak};
use crate::{now_ms, AppState};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelView {
    #[serde(flatten)]
    model: Model,
    installed: bool,
    path: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanView {
    say: String,
    steps: Vec<StepView>,
    active_item_id: Option<String>,
}

#[derive(Serialize)]
pub struct StepView {
    step: Step,
    label: String,
}

#[derive(Serialize)]
pub struct DesignView {
    name: String,
    changes: std::collections::BTreeMap<String, String>,
}

#[tauri::command]
pub fn get_speech_settings(state: tauri::State<SpeechState>) -> SpeechSettings {
    state.settings()
}

#[tauri::command]
pub fn set_speech_settings(state: tauri::State<SpeechState>, settings: SpeechSettings) -> Result<SpeechSettings, String> {
    state.save(settings)
}

#[tauri::command]
pub fn get_speech_status(state: tauri::State<SpeechState>) -> Status {
    state.status()
}

#[tauri::command]
pub fn start_listening(app: tauri::AppHandle) -> Result<(), String> {
    listen::start(app)
}

#[tauri::command]
pub fn stop_listening(state: tauri::State<SpeechState>) {
    state.end();
}

#[tauri::command]
pub fn dismiss_suggestion(app: tauri::AppHandle, id: Option<u64>) {
    state(&app).update(&app, |s| s.suggestions.retain(|x| id.is_some_and(|id| x.id != id)));
}

#[tauri::command]
pub fn clear_speech_error(app: tauri::AppHandle) {
    state(&app).update(&app, |s| s.error = None);
}

#[tauri::command]
pub fn list_microphones() -> Vec<String> {
    capture::microphones()
}

#[tauri::command]
pub fn list_speech_models(app: tauri::AppHandle) -> Vec<ModelView> {
    MODELS
        .iter()
        .map(|model| {
            let path = downloads::path(&app, model);
            ModelView { model: *model, installed: path.is_file(), path: path.to_string_lossy().into_owned() }
        })
        .collect()
}

#[tauri::command]
pub async fn download_speech_model(app: tauri::AppHandle, id: String) -> Result<String, String> {
    let path = downloads::fetch(app.clone(), id).await.map_err(|e| e.to_string())?;
    let current = state(&app).settings();
    if current.server_model.trim().is_empty() {
        state(&app).save(SpeechSettings { server_model: path.clone(), ..current })?;
    }
    Ok(path)
}

#[tauri::command]
pub fn cancel_speech_download(state: tauri::State<SpeechState>) {
    state.download_stop.store(true, Ordering::Release);
}

#[tauri::command]
pub async fn test_speech(app: tauri::AppHandle) -> Result<String, String> {
    if state(&app).status().listening {
        return Err("Stop listening first; the microphone is in use.".into());
    }
    let settings = state(&app).settings();
    settings.allowed(&settings.stt_url)?;
    tauri::async_runtime::spawn_blocking(move || {
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let _server = server::ensure(&settings, &stop).map_err(|e| e.to_string())?;
        let (tx, rx) = crossbeam::channel::bounded(256);
        let (halt, broken) = (stop.clone(), std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)));
        let name = settings.microphone.clone();
        let capture = std::thread::spawn(move || capture::run(&name, tx, halt, broken));
        let mut heard: Vec<f32> = Vec::new();
        let until = std::time::Instant::now() + Duration::from_secs(5);
        while std::time::Instant::now() < until {
            if let Ok(chunk) = rx.recv_timeout(Duration::from_millis(100)) {
                heard.extend(chunk);
            }
        }
        stop.store(true, Ordering::Release);
        capture.join().map_err(|_| "The microphone stopped unexpectedly.".to_string())?.map_err(|e| e.to_string())?;
        if heard.is_empty() {
            return Err("The microphone gave no sound. Check that it is plugged in and not muted.".to_string());
        }
        tauri::async_runtime::block_on(listen::transcribe(&settings, &heard)).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn speak_text(app: tauri::AppHandle, text: String) -> Result<(), String> {
    speak::say(&app, &text)
}

#[tauri::command]
pub fn speak_slide(app: tauri::AppHandle) -> Result<(), String> {
    let text = app.state::<AppState>().snapshot.read().map_err(|e| e.to_string())?.program_state.active_text.clone();
    speak::say(&app, &text)
}

#[tauri::command]
pub fn stop_speaking(app: tauri::AppHandle) {
    speak::stop(&app);
}

fn titles(app: &tauri::AppHandle) -> (Vec<String>, Option<String>) {
    let snapshot = app.state::<AppState>().snapshot.read().map(|s| s.clone()).unwrap_or_default();
    let list = snapshot.service.as_ref().map(|s| s.items.iter().filter_map(|i| i.title.clone()).filter(|t| !t.trim().is_empty()).collect()).unwrap_or_default();
    let active = snapshot.program_state.active_item_id.as_deref().and_then(|id| snapshot.service.as_ref()?.item(id)?.title.clone());
    (list, active)
}

#[tauri::command]
pub async fn assistant_ask(app: tauri::AppHandle, request: String) -> Result<PlanView, String> {
    let plan = match slash(&request) {
        Some(plan) => plan.map_err(|e| e.to_string())?,
        None => {
            let settings = state(&app).settings();
            let (list, active) = titles(&app);
            ai::assist(&settings, &request, active.as_deref(), &list).await.map_err(|e| e.to_string())?
        }
    };
    let active_item_id = app.state::<AppState>().snapshot.read().ok().and_then(|s| s.program_state.active_item_id.clone());
    Ok(PlanView { say: plan.say, steps: plan.steps.into_iter().map(|step| StepView { label: describe(&step), step }).collect(), active_item_id })
}

#[tauri::command]
pub fn assistant_do(app: tauri::AppHandle, step: Step) -> Result<(), String> {
    let engine = app.state::<AppState>();
    match validate(step).map_err(|e| e.to_string())? {
        Step::ShowVerse { .. } => Err("Showing a verse is done from the Bible dialog.".into()),
        Step::Next => crate::input::perform(&app, InputAction::Next),
        Step::Previous => crate::input::perform(&app, InputAction::Previous),
        Step::Black => crate::input::perform(&app, InputAction::Black),
        Step::Clear => crate::input::perform(&app, InputAction::Clear),
        Step::Logo => crate::input::perform(&app, InputAction::Logo),
        Step::Live => crate::input::perform(&app, InputAction::Live),
        Step::GoToItem { title } => {
            let wanted = title.trim().to_lowercase();
            let found = engine.snapshot.read().map_err(|e| e.to_string())?.service.as_ref().and_then(|service| {
                let named = |i: &&protocol::SessionItem| i.title.as_deref().map(str::to_lowercase);
                service.items.iter().find(|i| named(i).as_deref() == Some(wanted.as_str())).or_else(|| service.items.iter().find(|i| named(i).is_some_and(|t| t.contains(&wanted)))).map(|i| i.id.clone())
            });
            let item_id = found.ok_or_else(|| format!("There is no item called “{title}” in this service."))?;
            engine.send(EngineCommand::GoToItem { item_id })
        }
        Step::Timer { minutes } => engine.send(EngineCommand::StageTimer { action: TimerAction::Start { duration_ms: minutes as u64 * 60_000 } }),
        Step::StageMessage { text } => engine.send(EngineCommand::SetStageMessage { text }),
        Step::ClearStageMessage => engine.send(EngineCommand::SetStageMessage { text: String::new() }),
        Step::Speak { text } => speak::say(&app, &text),
    }
}

#[tauri::command]
pub async fn design_look(app: tauri::AppHandle, request: String) -> Result<DesignView, String> {
    let settings = state(&app).settings();
    let design = ai::design(&settings, &request).await.map_err(|e| e.to_string())?;
    Ok(DesignView { name: design.name, changes: design.changes })
}

fn translated_copy(song: &Song, language: &str, lines: &[String]) -> Result<Song, String> {
    let mut next = lines.iter().cloned();
    let mut ids = std::collections::HashMap::new();
    let mut sections = Vec::new();
    for section in &song.current.sections {
        let count = lines_of(&section.lyrics).len();
        let part: Vec<String> = next.by_ref().take(count).collect();
        let id = new_id();
        ids.insert(section.id.clone(), id.clone());
        sections.push(Section { id, lyrics: rebuild(&section.lyrics, &part).map_err(|e| e.to_string())?, ..section.clone() });
    }
    let arrangement = song.current.arrangement.iter().filter_map(|id| ids.get(id).cloned()).collect();
    let mut tags = song.tags.clone();
    tags.push(language.to_lowercase());
    Ok(Song {
        id: new_id(),
        title: format!("{} ({language})", song.title),
        archived: false,
        credits: song.credits.clone(),
        key: song.key.clone(),
        tags,
        current: SongVersion { id: new_id(), number: 1, sections, arrangement, background: None, cues: Vec::new(), look: song.current.look.clone() },
    })
}

#[tauri::command]
pub async fn translate_song(app: tauri::AppHandle, id: String, language: String) -> Result<Song, String> {
    let song = {
        let engine = app.state::<AppState>();
        let db = engine.db.lock().map_err(|e| e.to_string())?;
        db.song(&id).map_err(|e| e.to_string())?.ok_or_else(|| "That song is no longer in the library.".to_string())?
    };
    let lines: Vec<String> = song.current.sections.iter().flat_map(|s| lines_of(&s.lyrics)).collect();
    if lines.is_empty() {
        return Err("This song has no lyrics to translate.".into());
    }
    let settings = state(&app).settings();
    let translated = ai::translate_lines(&settings, &lines, language.trim()).await.map_err(|e| e.to_string())?;
    let copy = translated_copy(&song, language.trim(), &translated)?;
    let engine = app.state::<AppState>();
    engine.db.lock().map_err(|e| e.to_string())?.insert_song(&copy, now_ms()).map_err(|e| e.to_string())?;
    Ok(copy)
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::model::{Credits, SectionKind};

    fn song() -> Song {
        let section = |id: &str, lyrics: &str| Section { id: id.into(), kind: SectionKind::Verse, number: Some(1), name: None, color: None, lyrics: lyrics.into() };
        Song {
            id: "s".into(),
            title: "Amazing Grace".into(),
            archived: false,
            credits: Credits::default(),
            key: Some("G".into()),
            tags: vec!["hymn".into()],
            current: SongVersion { id: "v".into(), number: 3, sections: vec![section("a", "One\nTwo\n\nThree"), section("b", "Four")], arrangement: vec!["a".into(), "b".into(), "a".into()], background: Some("bg".into()), cues: Vec::new(), look: None },
        }
    }

    #[test]
    fn a_translated_copy_keeps_the_shape_and_gets_new_ids() {
        let original = song();
        let lines: Vec<String> = ["Isa", "Dalawa", "Tatlo", "Apat"].map(String::from).to_vec();
        let copy = translated_copy(&original, "Tagalog", &lines).unwrap();
        assert_eq!(copy.title, "Amazing Grace (Tagalog)");
        assert_eq!(copy.current.sections[0].lyrics, "Isa\nDalawa\n\nTatlo");
        assert_eq!(copy.current.sections[1].lyrics, "Apat");
        assert_eq!(copy.current.arrangement.len(), 3);
        assert_eq!(copy.current.arrangement[0], copy.current.arrangement[2]);
        assert!(copy.current.arrangement.iter().all(|id| copy.current.sections.iter().any(|s| s.id == *id)));
        assert_ne!(copy.id, original.id);
        assert_eq!((copy.current.number, copy.current.background.as_deref(), copy.tags.last().map(String::as_str)), (1, None, Some("tagalog")));
        assert_eq!(original.current.sections[0].lyrics, "One\nTwo\n\nThree");
    }

    #[test]
    fn a_translation_with_the_wrong_number_of_lines_is_refused() {
        assert!(translated_copy(&song(), "Tagalog", &["Isa".to_string()]).is_err());
    }
}
