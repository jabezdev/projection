use std::collections::HashMap;
use std::path::Path;

use persistence::Repository;
use protocol::model::{new_id, EmphasisCue, ItemContent, MediaFile, Service, ServiceItem, Song, Theme};
use protocol::SHADER_PREFIX;

use crate::library::MEDIA_FOLDER;

#[derive(Debug, Default)]
pub struct Imported {
    pub service_id: String,
    pub title: String,
    pub songs_added: usize,
    pub songs_reused: usize,
    pub media_added: usize,
    pub media_reused: usize,
    pub media_missing: Vec<String>,
    pub themes: Vec<Theme>,
}

fn lyrics(song: &Song) -> String {
    interchange::fingerprint(&song.title, &song.current.sections.iter().map(|s| s.lyrics.as_str()).collect::<Vec<_>>())
}

fn hint(entry: &str) -> String {
    let name = entry.rsplit('/').next().unwrap_or(entry);
    let trimmed = name.trim_start_matches(|c: char| c.is_ascii_digit());
    trimmed.strip_prefix('-').filter(|_| trimmed.len() < name.len()).unwrap_or(name).to_string()
}

fn same_theme(a: &Theme, b: &Theme) -> bool {
    serde_json::to_value(a).ok() == serde_json::to_value(b).ok()
}

struct Maps {
    media: HashMap<String, String>,
    themes: HashMap<String, String>,
    songs: HashMap<String, (String, Option<Vec<String>>)>,
}

fn remap_cues(cues: &mut [EmphasisCue], themes: &HashMap<String, String>) {
    for cue in cues {
        if let Some(id) = themes.get(&cue.theme_id) {
            cue.theme_id = id.clone();
        }
    }
}

fn remap_item(item: &mut ServiceItem, maps: &Maps, section_maps: &HashMap<String, HashMap<String, String>>) {
    item.id = new_id();
    if let Some(background) = item.background.as_mut().filter(|b| !b.starts_with(SHADER_PREFIX)) {
        *background = maps.media.get(background).cloned().unwrap_or_default();
    }
    match &mut item.content {
        ItemContent::Song(entry) => {
            let original = entry.song_id.clone();
            entry.version_id = None;
            if let Some((id, _)) = maps.songs.get(&original) {
                entry.song_id = id.clone();
            }
            if let Some(sections) = section_maps.get(&original) {
                for step in entry.arrangement.iter_mut().flatten() {
                    step.section_id = step.section_id.as_ref().map(|s| sections.get(s).cloned().unwrap_or_else(|| s.clone()));
                }
            }
            if let Some(cues) = entry.cues.as_mut() {
                remap_cues(cues, &maps.themes);
            }
        }
        ItemContent::Media { media_id, .. } => *media_id = maps.media.get(media_id).cloned().unwrap_or_default(),
        ItemContent::Presentation { media_id: Some(id), .. } => *id = maps.media.get(id).cloned().unwrap_or_default(),
        _ => {}
    }
}

pub fn import(db: &Repository, existing_themes: &[Theme], data_dir: &Path, package: &Path, now_ms: i64) -> anyhow::Result<Imported> {
    let mut opened = interchange::open_package(std::fs::File::open(package)?)?;
    let folder = data_dir.join(MEDIA_FOLDER);
    let library = db.list_media_files()?;
    let mut report = Imported::default();
    let mut maps = Maps { media: HashMap::new(), themes: HashMap::new(), songs: HashMap::new() };
    let mut new_media: Vec<MediaFile> = Vec::new();
    for packed in opened.media.clone() {
        let Some(entry) = packed.file.as_deref() else {
            maps.media.insert(packed.media.id.clone(), String::new());
            report.media_missing.push(packed.media.title.clone());
            continue;
        };
        let same = library.iter().find(|m| {
            m.kind == packed.media.kind && m.path.as_deref().and_then(|p| std::fs::metadata(p).ok()).is_some_and(|meta| meta.len() == packed.bytes) && packed.sha256.is_some() && m.path.as_deref().and_then(|p| interchange::sha256_file(Path::new(p)).ok()) == packed.sha256
        });
        if let Some(existing) = same {
            maps.media.insert(packed.media.id.clone(), existing.id.clone());
            report.media_reused += 1;
            continue;
        }
        let (path, sha) = opened.extract(entry, &folder, &hint(entry))?;
        let path = std::fs::canonicalize(path)?;
        let file = MediaFile { id: new_id(), hash: Some(sha), path: Some(path.to_string_lossy().into_owned()), ..packed.media.clone() };
        maps.media.insert(packed.media.id.clone(), file.id.clone());
        new_media.push(file);
        report.media_added += 1;
    }
    for theme in opened.themes.clone() {
        match existing_themes.iter().find(|t| t.id == theme.id && same_theme(t, &theme)) {
            Some(existing) => maps.themes.insert(theme.id.clone(), existing.id.clone()),
            None => {
                let id = new_id();
                let mut copy = Theme { id: id.clone(), ..theme.clone() };
                if let Some(motion) = copy.motion.as_mut() {
                    motion.id = new_id();
                }
                report.themes.push(copy);
                maps.themes.insert(theme.id.clone(), id)
            }
        };
    }
    let known: HashMap<String, Song> = db.list_library(false)?.into_iter().map(|s| (lyrics(&s), s)).collect();
    let mut new_songs: Vec<Song> = Vec::new();
    let mut section_maps: HashMap<String, HashMap<String, String>> = HashMap::new();
    for packed in &opened.songs {
        if let Some(existing) = known.get(&lyrics(packed)) {
            let sections = packed.current.sections.iter().zip(&existing.current.sections).map(|(a, b)| (a.id.clone(), b.id.clone())).collect();
            section_maps.insert(packed.id.clone(), sections);
            maps.songs.insert(packed.id.clone(), (existing.id.clone(), None));
            report.songs_reused += 1;
            continue;
        }
        let mut song = packed.clone();
        song.id = new_id();
        song.archived = false;
        song.current.id = new_id();
        song.current.number = 1;
        if let Some(background) = song.current.background.as_mut().filter(|b| !b.starts_with(SHADER_PREFIX)) {
            *background = maps.media.get(background).cloned().unwrap_or_default();
        }
        remap_cues(&mut song.current.cues, &maps.themes);
        maps.songs.insert(packed.id.clone(), (song.id.clone(), None));
        new_songs.push(song);
        report.songs_added += 1;
    }
    let mut service: Service = opened.service.clone();
    service.id = new_id();
    service.ended_at_ms = None;
    for item in &mut service.items {
        if let ItemContent::Presentation { slides, .. } = &mut item.content {
            let mut extracted = Vec::new();
            for entry in slides.iter() {
                let (path, _) = opened.extract(entry, &folder, &hint(entry))?;
                extracted.push(std::fs::canonicalize(path)?.to_string_lossy().into_owned());
            }
            *slides = extracted;
        }
        remap_item(item, &maps, &section_maps);
        if matches!(&item.content, ItemContent::Media { media_id, .. } if media_id.is_empty()) {
            item.content = ItemContent::Text { steps: Vec::new() };
        }
    }
    for song in &mut new_songs {
        song.current.background = song.current.background.take().filter(|b| !b.is_empty());
    }
    service.items.iter_mut().for_each(|i| i.background = i.background.take().filter(|b| !b.is_empty()));
    db.import_records(&new_media, &new_songs, &service, now_ms)?;
    report.service_id = service.id;
    report.title = service.title;
    Ok(report)
}
