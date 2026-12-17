use std::path::Path;

use anyhow::Context;
use persistence::Repository;
use protocol::model::{ItemContent, Song, Theme};

pub fn export(db: &Repository, themes: &[Theme], service_id: &str, include_media: bool, dest: &Path, created: &str) -> anyhow::Result<interchange::PackageSummary> {
    let service = db.service(service_id)?.with_context(|| format!("service {service_id} not found"))?;
    let mut songs: Vec<Song> = Vec::new();
    for item in &service.items {
        let ItemContent::Song(entry) = &item.content else { continue };
        if songs.iter().any(|s| s.id == entry.song_id) {
            continue;
        }
        let Some(mut song) = db.song(&entry.song_id)? else { continue };
        if let Some(version) = entry.version_id.as_deref().filter(|v| *v != song.current.id) {
            if let Some(pinned) = db.song_version(version)? {
                song.current = pinned;
            }
        }
        songs.push(song);
    }
    let media = interchange::media_ids(&service, &songs).iter().filter_map(|id| db.media_file(id).transpose()).collect::<anyhow::Result<Vec<_>>>()?;
    let used = interchange::theme_ids(&service, &songs);
    let themes = themes.iter().filter(|t| used.contains(&t.id)).cloned().collect();
    let partial = dest.with_extension("partial");
    let result = (|| {
        let file = std::fs::File::create(&partial).with_context(|| format!("create {}", partial.display()))?;
        let source = interchange::PackageSource { service, songs, media, themes, include_media };
        interchange::write_package(source, env!("CARGO_PKG_VERSION"), created, file)
    })();
    match result {
        Ok(summary) => {
            std::fs::rename(&partial, dest).with_context(|| format!("write {}", dest.display()))?;
            Ok(summary)
        }
        Err(e) => {
            let _ = std::fs::remove_file(&partial);
            Err(e)
        }
    }
}
