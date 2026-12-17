use std::path::PathBuf;

use tauri_plugin_dialog::DialogExt;

pub type Filter<'a> = (&'a str, &'a [&'a str]);

fn builder<'a>(app: &tauri::AppHandle, title: &str, filters: &[Filter<'a>]) -> tauri_plugin_dialog::FileDialogBuilder<tauri::Wry> {
    let mut dialog = app.dialog().file().set_title(title);
    for (name, extensions) in filters {
        dialog = dialog.add_filter(*name, extensions);
    }
    dialog
}

pub async fn open_files(app: &tauri::AppHandle, title: &str, filters: &[Filter<'_>]) -> Result<Vec<PathBuf>, String> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    builder(app, title, filters).pick_files(move |files| { let _ = sender.send(files); });
    receiver.await.map_err(|e| e.to_string())?.unwrap_or_default().into_iter().map(|f| f.into_path().map_err(|e| e.to_string())).collect()
}

pub async fn open_file(app: &tauri::AppHandle, title: &str, filters: &[Filter<'_>]) -> Result<Option<PathBuf>, String> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    builder(app, title, filters).pick_file(move |file| { let _ = sender.send(file); });
    receiver.await.map_err(|e| e.to_string())?.map(|f| f.into_path().map_err(|e| e.to_string())).transpose()
}

pub async fn save_file(app: &tauri::AppHandle, title: &str, name: &str, filters: &[Filter<'_>]) -> Result<Option<PathBuf>, String> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    builder(app, title, filters).set_file_name(name).save_file(move |file| { let _ = sender.send(file); });
    receiver.await.map_err(|e| e.to_string())?.map(|f| f.into_path().map_err(|e| e.to_string())).transpose()
}

pub async fn open_folder(app: &tauri::AppHandle, title: &str) -> Result<Option<PathBuf>, String> {
    let (sender, receiver) = tokio::sync::oneshot::channel();
    builder(app, title, &[]).pick_folder(move |folder| { let _ = sender.send(folder); });
    receiver.await.map_err(|e| e.to_string())?.map(|f| f.into_path().map_err(|e| e.to_string())).transpose()
}
