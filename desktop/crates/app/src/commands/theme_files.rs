use serde::Serialize;
use tauri::Manager;

use super::dialogs::{open_files, save_file};
use super::DataDir;
use crate::library::MEDIA_FOLDER;
use crate::AppState;

const EXTENSIONS: [&str; 1] = ["paltotheme"];

#[derive(Serialize)]
pub struct ThemeImport {
    imported: Vec<protocol::model::Theme>,
    failed: Vec<String>,
    fonts: Vec<String>,
}

#[tauri::command]
pub async fn export_theme(app: tauri::AppHandle, theme_id: String) -> Result<Option<String>, String> {
    let theme = app.state::<AppState>().snapshot.read().map_err(|e| e.to_string())?.themes.iter().find(|t| t.id == theme_id).cloned().ok_or("That theme no longer exists.")?;
    let name = format!("{}.paltotheme", interchange::safe_name(&theme.name));
    let Some(dest) = save_file(&app, "Export theme", &name, &[("PALTO theme", EXTENSIONS.as_slice())]).await? else { return Ok(None) };
    tauri::async_runtime::spawn_blocking(move || {
        let file = std::fs::File::create(&dest).map_err(|e| format!("Creating {}: {e}", dest.display()))?;
        interchange::write_theme_file(&theme, env!("CARGO_PKG_VERSION"), file).map_err(|e| format!("{e:#}"))?;
        Ok(Some(dest.to_string_lossy().into_owned()))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn import_themes(app: tauri::AppHandle) -> Result<Option<ThemeImport>, String> {
    let paths = open_files(&app, "Import themes", &[("PALTO theme", EXTENSIONS.as_slice())]).await?;
    if paths.is_empty() {
        return Ok(None);
    }
    tauri::async_runtime::spawn_blocking(move || {
        let folder = app.state::<DataDir>().0.join(MEDIA_FOLDER);
        let mut result = ThemeImport { imported: Vec::new(), failed: Vec::new(), fonts: Vec::new() };
        for path in paths {
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            match std::fs::File::open(&path).map_err(anyhow::Error::from).and_then(|file| interchange::read_theme_file(file, &folder)) {
                Ok(imported) => {
                    app.state::<AppState>().send(core_engine::EngineCommand::SaveTheme { theme: imported.theme.clone() })?;
                    result.fonts.extend(imported.fonts);
                    result.imported.push(imported.theme);
                }
                Err(e) => result.failed.push(format!("{name}: {e:#}")),
            }
        }
        result.fonts.sort();
        result.fonts.dedup();
        Ok(Some(result))
    })
    .await
    .map_err(|e| e.to_string())?
}
