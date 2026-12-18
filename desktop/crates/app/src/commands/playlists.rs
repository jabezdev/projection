use std::path::{Path, PathBuf};
use std::sync::Mutex;

use protocol::{AudioPlaylist, MAX_CROSSFADE_MS};

use crate::settings::{load_or_set_aside, write_atomic};

pub const PLAYLISTS_FILENAME: &str = "audio-playlists.json";

pub struct PlaylistStore {
    playlists: Mutex<Vec<AudioPlaylist>>,
    path: PathBuf,
}

impl PlaylistStore {
    pub fn load(dir: &Path, now_ms: i64) -> (Self, Option<PathBuf>) {
        let path = dir.join(PLAYLISTS_FILENAME);
        let loaded = load_or_set_aside::<Vec<AudioPlaylist>>(&path, now_ms);
        (Self { playlists: Mutex::new(loaded.value), path }, loaded.set_aside)
    }

    pub fn list(&self) -> Result<Vec<AudioPlaylist>, String> {
        Ok(self.playlists.lock().map_err(|e| e.to_string())?.clone())
    }

    pub fn save(&self, mut playlist: AudioPlaylist) -> Result<AudioPlaylist, String> {
        playlist.name = playlist.name.trim().to_string();
        if playlist.name.is_empty() {
            return Err("Give the playlist a name.".into());
        }
        if playlist.id.trim().is_empty() {
            playlist.id = protocol::model::new_id();
        }
        playlist.crossfade_ms = playlist.crossfade_ms.min(MAX_CROSSFADE_MS);
        playlist.tracks.retain(|t| !t.path.trim().is_empty());
        for track in &mut playlist.tracks {
            if track.id.trim().is_empty() {
                track.id = protocol::model::new_id();
            }
        }
        let mut guard = self.playlists.lock().map_err(|e| e.to_string())?;
        if let Some(existing) = guard.iter_mut().find(|p| p.id == playlist.id) {
            *existing = playlist.clone();
        } else {
            guard.push(playlist.clone());
        }
        write_atomic(&self.path, &*guard).map_err(|e| format!("Saving playlists: {e}"))?;
        Ok(playlist)
    }

    pub fn delete(&self, id: &str) -> Result<(), String> {
        let mut guard = self.playlists.lock().map_err(|e| e.to_string())?;
        guard.retain(|p| p.id != id);
        write_atomic(&self.path, &*guard).map_err(|e| format!("Saving playlists: {e}"))
    }
}

#[tauri::command]
pub fn list_audio_playlists(store: tauri::State<PlaylistStore>) -> Result<Vec<AudioPlaylist>, String> {
    store.list()
}

#[tauri::command]
pub fn save_audio_playlist(store: tauri::State<PlaylistStore>, playlist: AudioPlaylist) -> Result<AudioPlaylist, String> {
    store.save(playlist)
}

#[tauri::command]
pub fn delete_audio_playlist(store: tauri::State<PlaylistStore>, id: String) -> Result<(), String> {
    store.delete(&id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::AudioPlaylistTrack;

    #[test]
    fn playlists_save_update_reload_and_delete() {
        let dir = std::env::temp_dir().join(format!("palto-playlists-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let (store, aside) = PlaylistStore::load(&dir, 1);
        assert!(aside.is_none());
        let saved = store.save(AudioPlaylist {
            id: String::new(),
            name: "  Sunday Walk-in  ".into(),
            tracks: vec![AudioPlaylistTrack { id: String::new(), title: "Intro".into(), path: "/audio/intro.mp3".into(), media_id: None }],
            looping: true,
            shuffle: true,
            crossfade_ms: 99_000,
        }).unwrap();
        assert_eq!(saved.name, "Sunday Walk-in");
        assert_eq!(saved.crossfade_ms, MAX_CROSSFADE_MS);
        assert!(!saved.id.is_empty() && !saved.tracks[0].id.is_empty());

        let (reloaded, _) = PlaylistStore::load(&dir, 2);
        assert_eq!(reloaded.list().unwrap(), vec![saved.clone()]);
        reloaded.delete(&saved.id).unwrap();
        assert!(reloaded.list().unwrap().is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
