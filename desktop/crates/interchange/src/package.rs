use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use protocol::model::{ItemContent, MediaFile, Service, Song, Theme};
use protocol::SHADER_PREFIX;

use crate::archive::{add_file, add_json, names_under, read_json, store_entry};
use crate::export::safe_name;

pub const FORMAT: &str = "palto-service";
pub const VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub format: String,
    pub version: u32,
    pub app: String,
    pub created: String,
    pub title: String,
    pub include_media: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackedMedia {
    pub media: MediaFile,
    pub file: Option<String>,
    pub bytes: u64,
    pub sha256: Option<String>,
}

pub struct Source {
    pub service: Service,
    pub songs: Vec<Song>,
    pub media: Vec<MediaFile>,
    pub themes: Vec<Theme>,
    pub include_media: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub songs: usize,
    pub media: usize,
    pub bytes: u64,
    pub missing: Vec<String>,
}

pub fn media_ids(service: &Service, songs: &[Song]) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    let mut add = |id: &str| {
        if !id.is_empty() && !id.starts_with(SHADER_PREFIX) && !ids.iter().any(|i| i == id) {
            ids.push(id.to_string());
        }
    };
    for item in &service.items {
        item.background.iter().for_each(|b| add(b));
        match &item.content {
            ItemContent::Media { media_id, .. } => add(media_id),
            ItemContent::Presentation { media_id: Some(id), .. } => add(id),
            _ => {}
        }
    }
    songs.iter().filter_map(|s| s.current.background.as_deref()).for_each(&mut add);
    ids
}

pub fn theme_ids(service: &Service, songs: &[Song]) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    let cues = songs.iter().flat_map(|s| s.current.cues.iter()).chain(service.items.iter().flat_map(|i| match &i.content {
        ItemContent::Song(song) => song.cues.iter().flatten().collect::<Vec<_>>(),
        _ => Vec::new(),
    }));
    for cue in cues {
        if !ids.contains(&cue.theme_id) {
            ids.push(cue.theme_id.clone());
        }
    }
    ids
}

pub fn write<W: Write + Seek>(source: Source, app: &str, created: &str, out: W) -> anyhow::Result<Summary> {
    let mut zip = zip::ZipWriter::new(out);
    let mut summary = Summary { songs: source.songs.len(), ..Summary::default() };
    let mut service = source.service.clone();
    for (index, item) in service.items.iter_mut().enumerate() {
        match &mut item.content {
            ItemContent::Presentation { slides, .. } => {
                let mut packed = Vec::new();
                for (n, slide) in slides.iter().enumerate() {
                    let path = Path::new(slide);
                    let name = format!("slides/{index}-{n}-{}", safe_name(&path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default()));
                    if source.include_media && path.is_file() {
                        summary.bytes += add_file(&mut zip, &name, path)?.0;
                        packed.push(name);
                    } else if !source.include_media || !path.is_file() {
                        summary.missing.push(path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default());
                    }
                }
                *slides = packed;
            }
            ItemContent::Capture { source, inputs, .. } => {
                *source = None;
                inputs.clear();
            }
            _ => {}
        }
    }
    let mut packed_media = Vec::new();
    for (n, media) in source.media.iter().enumerate() {
        let path = media.path.as_deref().map(PathBuf::from).filter(|p| p.is_file());
        let mut entry = PackedMedia { media: MediaFile { path: None, ..media.clone() }, file: None, bytes: 0, sha256: media.hash.clone() };
        match path.filter(|_| source.include_media) {
            Some(path) => {
                let name = format!("media/{n}-{}", safe_name(&path.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default()));
                let (bytes, sha) = add_file(&mut zip, &name, &path)?;
                entry.file = Some(name);
                entry.bytes = bytes;
                entry.sha256 = Some(sha);
                summary.bytes += bytes;
                summary.media += 1;
            }
            None => summary.missing.push(media.title.clone()),
        }
        packed_media.push(entry);
    }
    let manifest = Manifest { format: FORMAT.into(), version: VERSION, app: app.into(), created: created.into(), title: service.title.clone(), include_media: source.include_media };
    add_json(&mut zip, "manifest.json", &manifest)?;
    add_json(&mut zip, "service.json", &service)?;
    add_json(&mut zip, "media.json", &packed_media)?;
    for (n, song) in source.songs.iter().enumerate() {
        add_json(&mut zip, &format!("songs/{n}.json"), song)?;
    }
    for (n, theme) in source.themes.iter().enumerate() {
        add_json(&mut zip, &format!("themes/{n}.json"), theme)?;
    }
    zip.finish()?;
    Ok(summary)
}

pub struct Opened<R: Read + Seek> {
    pub manifest: Manifest,
    pub service: Service,
    pub songs: Vec<Song>,
    pub themes: Vec<Theme>,
    pub media: Vec<PackedMedia>,
    archive: zip::ZipArchive<R>,
}

pub fn open<R: Read + Seek>(reader: R) -> anyhow::Result<Opened<R>> {
    let mut archive = zip::ZipArchive::new(reader).map_err(|_| anyhow::anyhow!("this is not a PALTO service package"))?;
    let manifest: Manifest = read_json(&mut archive, "manifest.json").map_err(|_| anyhow::anyhow!("this is not a PALTO service package"))?;
    anyhow::ensure!(manifest.format == FORMAT, "this is not a PALTO service package");
    anyhow::ensure!(manifest.version <= VERSION, "this package was made by a newer PALTO (package version {}). Update PALTO to open it.", manifest.version);
    let service: Service = read_json(&mut archive, "service.json")?;
    let media: Vec<PackedMedia> = read_json(&mut archive, "media.json")?;
    let mut songs = Vec::new();
    for name in names_under(&mut archive, "songs/") {
        songs.push(read_json(&mut archive, &name)?);
    }
    let mut themes = Vec::new();
    for name in names_under(&mut archive, "themes/") {
        themes.push(read_json(&mut archive, &name)?);
    }
    Ok(Opened { manifest, service, songs, themes, media, archive })
}

impl<R: Read + Seek> Opened<R> {
    pub fn extract(&mut self, entry: &str, folder: &Path, hint: &str) -> anyhow::Result<(PathBuf, String)> {
        store_entry(&mut self.archive, entry, folder, hint)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive::temp_folder;
    use protocol::model::{new_id, MediaKind, ServiceItem, SongItem};

    fn media_item(id: &str) -> ServiceItem {
        ServiceItem { id: new_id(), title: None, notes: None, background: None, content: ItemContent::Media { media_id: id.into(), options: Default::default() } }
    }

    fn build(folder: &Path, include_media: bool) -> (Vec<u8>, Summary) {
        let file = folder.join("clip.mp4");
        std::fs::write(&file, b"video bytes").unwrap();
        let slide = folder.join("slide1.png");
        std::fs::write(&slide, b"slide").unwrap();
        let song = crate::from_text::plain_text("Title: Grace\n\nVerse 1\nOne", "x").into_song().unwrap();
        let items = vec![
            media_item("m1"),
            media_item("gone"),
            ServiceItem { id: new_id(), title: None, notes: None, background: Some("shader:aurora".into()), content: ItemContent::Song(SongItem { song_id: song.id.clone(), version_id: None, key: None, arrangement: None, cues: None }) },
            ServiceItem { id: new_id(), title: None, notes: None, background: None, content: ItemContent::Presentation { media_id: None, slides: vec![slide.to_string_lossy().into_owned()], sections: Vec::new() } },
        ];
        let service = Service { id: new_id(), scheduled_at_ms: 5, title: "Sunday".into(), leader: None, notes: None, ended_at_ms: None, items };
        let media = vec![
            MediaFile { id: "m1".into(), title: "Clip".into(), kind: MediaKind::Video, hash: None, path: Some(file.to_string_lossy().into_owned()), tags: Vec::new(), defaults: None },
            MediaFile { id: "gone".into(), title: "Lost".into(), kind: MediaKind::Image, hash: None, path: Some("/missing.png".into()), tags: Vec::new(), defaults: None },
        ];
        let mut out = std::io::Cursor::new(Vec::new());
        let summary = write(Source { service, songs: vec![song], media, themes: Vec::new(), include_media }, "0.5.0", "now", &mut out).unwrap();
        (out.into_inner(), summary)
    }

    #[test]
    fn media_used_by_a_service_is_listed_once() {
        let folder = temp_folder();
        let (bytes, _) = build(&folder, true);
        let opened = open(std::io::Cursor::new(bytes)).unwrap();
        assert_eq!(media_ids(&opened.service, &opened.songs), ["m1", "gone"]);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_package_round_trips_with_its_media() {
        let folder = temp_folder();
        let (bytes, summary) = build(&folder, true);
        assert_eq!((summary.songs, summary.media, summary.missing.clone()), (1, 1, vec!["Lost".to_string()]));
        let mut opened = open(std::io::Cursor::new(bytes)).unwrap();
        assert_eq!(opened.manifest.title, "Sunday");
        assert_eq!(opened.songs[0].title, "Grace");
        let clip = opened.media.iter().find(|m| m.media.id == "m1").unwrap().clone();
        assert!(clip.sha256.is_some() && clip.media.path.is_none());
        let target = temp_folder();
        let (path, sha) = opened.extract(clip.file.as_deref().unwrap(), &target, "clip.mp4").unwrap();
        assert_eq!(std::fs::read(path).unwrap(), b"video bytes");
        assert_eq!(Some(sha), clip.sha256);
        let ItemContent::Presentation { slides, .. } = opened.service.items[3].content.clone() else { panic!("presentation") };
        assert_eq!(slides.len(), 1);
        assert!(slides[0].starts_with("slides/"));
        assert!(opened.extract(&slides[0], &target, "slide1.png").is_ok());
        std::fs::remove_dir_all(folder).unwrap();
        std::fs::remove_dir_all(target).unwrap();
    }

    #[test]
    fn a_package_without_media_keeps_the_records() {
        let folder = temp_folder();
        let (bytes, summary) = build(&folder, false);
        assert_eq!(summary.media, 0);
        let opened = open(std::io::Cursor::new(bytes)).unwrap();
        assert!(opened.media.iter().all(|m| m.file.is_none()));
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn other_zip_files_and_newer_versions_are_refused() {
        let mut out = std::io::Cursor::new(Vec::new());
        {
            let mut zip = zip::ZipWriter::new(&mut out);
            add_json(&mut zip, "manifest.json", &Manifest { format: FORMAT.into(), version: 99, app: "9".into(), created: String::new(), title: String::new(), include_media: true }).unwrap();
            zip.finish().unwrap();
        }
        assert!(open(std::io::Cursor::new(out.into_inner())).err().unwrap().to_string().contains("newer PALTO"));
        assert!(open(std::io::Cursor::new(b"not a zip".to_vec())).is_err());
    }
}
