use protocol::model::{MediaFile, MediaKind};
use protocol::{EngineCommand, Origin};
use room::audience::Status;
use room::inbox::Kind;
use serde::Serialize;
use tauri::Manager;

use super::view::{view, RoomView};
use super::RoomState;
use crate::commands::{add_media, import_into_library, ChosenPdf};

fn origin() -> Origin {
    Origin::local("operator window")
}

#[tauri::command]
pub fn get_room(state: tauri::State<RoomState>) -> RoomView {
    view(&state.room, &state.pairing)
}

#[tauri::command]
pub fn room_chat_send(state: tauri::State<RoomState>, to: Option<String>, text: String) -> Result<(), String> {
    state.room.write(|s| s.chat.from_operator(to.as_deref().filter(|id| !id.is_empty()), &text, crate::now_ms())).map(|_| ())
}

#[tauri::command]
pub fn room_chat_read(state: tauri::State<RoomState>) {
    if state.room.read(|s| s.chat.unread()) > 0 {
        state.room.write(|s| s.chat.read_all());
    }
}

#[derive(Serialize)]
pub struct Accepted {
    media: Option<MediaFile>,
    pdf: Option<String>,
}

#[tauri::command]
pub async fn room_upload_accept(app: tauri::AppHandle, state: tauri::State<'_, RoomState>, id: u64) -> Result<Accepted, String> {
    let upload = state.room.read(|s| s.inbox.find(id).cloned()).ok_or("That file is no longer waiting")?;
    let accepted = if upload.kind == Kind::Pdf {
        app.state::<ChosenPdf>().choose(upload.path.clone());
        Accepted { media: None, pdf: Some(upload.name.clone()) }
    } else {
        let copy = import_into_library(&app, upload.path.clone()).await?;
        let _ = std::fs::remove_file(&upload.path);
        let kind = match upload.kind {
            Kind::Video => MediaKind::Video,
            Kind::Audio => MediaKind::Audio,
            _ => MediaKind::Image,
        };
        let title = upload.name.rsplit_once('.').map_or(upload.name.as_str(), |(stem, _)| stem).to_string();
        Accepted { media: Some(add_media(&app, title, kind, copy)?), pdf: None }
    };
    state.room.write(|s| s.inbox.take(id));
    Ok(accepted)
}

#[tauri::command]
pub fn room_upload_decline(state: tauri::State<RoomState>, id: u64) {
    state.room.write(|s| s.inbox.decline(id));
}

#[tauri::command]
pub fn room_poll_start(state: tauri::State<RoomState>, question: String, options: Vec<String>) -> Result<(), String> {
    state.room.write(|s| s.audience.start_poll(&question, &options))
}

#[tauri::command]
pub fn room_poll_close(state: tauri::State<RoomState>) {
    state.room.write(|s| s.audience.close_poll());
}

#[tauri::command]
pub fn room_poll_end(state: tauri::State<RoomState>) {
    state.room.write(|s| s.audience.end_poll());
}

#[tauri::command]
pub fn room_poll_show(state: tauri::State<RoomState>) -> Result<(), String> {
    let text = state.room.read(|s| s.audience.poll_text()).ok_or("There is no poll to show")?;
    state.actions.command(EngineCommand::SetActiveText { text }, &origin())
}

#[tauri::command]
pub fn room_qa_open(state: tauri::State<RoomState>, open: bool) {
    state.room.write(|s| s.audience.set_qa_open(open));
}

#[tauri::command]
pub fn room_question_set(state: tauri::State<RoomState>, id: u64, status: Status) {
    state.room.write(|s| s.audience.moderate(id, status));
}

#[tauri::command]
pub fn room_question_remove(state: tauri::State<RoomState>, id: u64) {
    state.room.write(|s| s.audience.remove_question(id));
}

#[tauri::command]
pub fn room_question_show(state: tauri::State<RoomState>, id: u64) -> Result<(), String> {
    let text = state.room.read(|s| s.audience.question_text(id)).ok_or("That question is gone")?;
    state.actions.command(EngineCommand::SetActiveText { text }, &origin())?;
    state.room.write(|s| s.audience.moderate(id, Status::Answered));
    Ok(())
}

#[tauri::command]
pub fn room_questions_clear(state: tauri::State<RoomState>) {
    state.room.write(|s| s.audience.clear_questions());
}

#[tauri::command]
pub fn room_questions_export(state: tauri::State<RoomState>) -> String {
    state.room.read(|s| s.audience.export())
}
