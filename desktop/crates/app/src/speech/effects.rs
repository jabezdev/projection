use core_engine::EngineCommand;
use speech::hearing::Effect;
use tauri::Manager;

use super::state::state;
use crate::AppState;

pub fn apply(app: &tauri::AppHandle, effect: Effect) {
    let engine = app.state::<AppState>();
    let result = match effect {
        Effect::Captions(text) => engine.send(EngineCommand::SetCaptions { text }),
        Effect::Suggest(heard) => {
            state(app).suggest(app, heard.reference, heard.confidence, heard.complete);
            Ok(())
        }
        Effect::Do(action) => crate::input::perform(app, action),
        Effect::Step(index) => engine.send(EngineCommand::GoToStep { index: index as u32 }),
        Effect::Translate(_) => Ok(()),
    };
    if let Err(e) = result {
        log::warn!("Applying what was heard: {e}");
    }
}
