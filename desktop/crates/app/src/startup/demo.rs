use std::collections::HashMap;
use std::path::Path;

use anyhow::{Context, Result};
use chrono::{Datelike, Local, TimeZone};
use persistence::{DemoBundle, Repository};
use protocol::model::{new_id, ItemContent, MediaFile, Service, ServiceItem, ServiceTemplate, Song};
use serde::Deserialize;
use sha2::{Digest, Sha256};

#[derive(Deserialize)]
struct Contents {
    title: String,
    notes: String,
    songs: Vec<Song>,
    media: Vec<MediaFile>,
    parts: HashMap<String, Vec<ServiceItem>>,
}

macro_rules! asset {
    ($name:literal) => { ($name, include_bytes!(concat!("../../assets/demo/", $name)).as_slice()) };
}

const FILES: &[(&str, &[u8])] = &[
    asset!("welcome.png"), asset!("logo.png"), asset!("offering.png"),
    asset!("special-number.png"), asset!("message-title.png"),
    asset!("message-provides.png"), asset!("message-presence.png"),
    asset!("message-goodness.png"), asset!("outreach.png"), asset!("closing.png"),
    asset!("countdown.mp4"), asset!("worship-loop.mp4"), asset!("offering-music.mp3"),
];

pub(super) fn install(repo: &Repository, data_dir: &Path, now_ms: i64) -> Result<Option<String>> {
    repo.seed_demo_bundle(now_ms, || prepare(data_dir, now_ms))
}

pub(crate) fn add(repo: &Repository, data_dir: &Path, now_ms: i64) -> Result<Service> {
    repo.add_demo_bundle(now_ms, || prepare(data_dir, now_ms))
}

fn prepare(data_dir: &Path, now_ms: i64) -> Result<DemoBundle> {
    let mut contents: Contents = serde_json::from_str(include_str!("../../../../fixtures/demo-sunday.json"))?;
    let mut paths = HashMap::new();
    let mut hashes = HashMap::new();
    for (name, bytes) in FILES {
        let file = crate::library::import_bytes(data_dir, &format!("Demo - {name}"), bytes)?;
        let file = std::fs::canonicalize(file)?;
        paths.insert(name.to_string(), file.to_string_lossy().into_owned());
        hashes.insert(name.to_string(), format!("{:x}", Sha256::digest(bytes)));
    }
    let mut media_ids = HashMap::new();
    for media in &mut contents.media {
        let name = media.path.take().context("demo media filename missing")?;
        media.path = Some(paths.get(&name).context("demo media asset missing")?.clone());
        media.hash = Some(hashes.get(&name).context("demo media hash missing")?.clone());
        let id = new_id();
        media_ids.insert(media.id.clone(), id.clone()); media.id = id;
    }
    let mut song_ids = HashMap::new();
    for song in &mut contents.songs {
        let id = new_id();
        song_ids.insert(song.id.clone(), id.clone()); song.id = id;
        song.current.id = new_id();
        if let Some(background) = song.current.background.as_mut() {
            if !background.starts_with("shader:") {
                *background = media_ids.get(background).context("demo song background missing")?.clone();
            }
        }
    }
    let mut template = ServiceTemplate::sunday();
    for part in &mut template.parts {
        part.items = contents.parts.remove(&part.id).context("Sunday section is missing from the demo")?;
        if part.optional { part.notes = Some("Optional section, included in this demo. Remove it if it is not part of your service.".into()); }
        for item in &mut part.items {
            match &mut item.content {
                ItemContent::Song(song) => song.song_id = song_ids.get(&song.song_id).context("demo song missing")?.clone(),
                ItemContent::Media { media_id, .. } => *media_id = media_ids.get(media_id).context("demo cue media missing")?.clone(),
                ItemContent::Presentation { slides, .. } => {
                    for slide in slides { *slide = paths.get(slide).context("demo slide missing")?.clone(); }
                }
                _ => {}
            }
        }
    }
    anyhow::ensure!(contents.parts.is_empty(), "demo contains an unknown Sunday section");
    let all_parts = template.parts.iter().map(|part| part.id.clone()).collect::<Vec<_>>();
    let mut service = template.instantiate(&all_parts, Some(&contents.title), next_sunday(now_ms)?);
    service.notes = Some(contents.notes);
    Ok(DemoBundle { service, songs: contents.songs, media: contents.media })
}

fn next_sunday(now_ms: i64) -> Result<i64> {
    let now = Local.timestamp_millis_opt(now_ms).single().context("invalid demo date")?;
    let days = (7 - now.weekday().num_days_from_sunday()) % 7;
    let mut date = now.date_naive() + chrono::Duration::days(days.into());
    let at = |date: chrono::NaiveDate| Local.from_local_datetime(&date.and_hms_opt(10, 0, 0).expect("10 AM")).earliest().context("invalid Sunday start time");
    if at(date)?.timestamp_millis() < now_ms { date += chrono::Duration::days(7); }
    Ok(at(date)?.timestamp_millis())
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::{SessionItemKind, VideoOptions};

    #[test]
    fn the_bundled_service_fills_every_sunday_section_and_resolves_offline() {
        let dir = std::env::temp_dir().join(format!("palto-demo-{}", uuid::Uuid::new_v4()));
        let repo = Repository::new(":memory:").unwrap();
        let now = crate::now_ms();
        let id = install(&repo, &dir, now).unwrap().unwrap();
        let service = repo.service(&id).unwrap().unwrap();
        let headings: Vec<_> = service.items.iter().filter(|item| matches!(item.content, ItemContent::Header)).map(|item| item.title.as_deref().unwrap()).collect();
        let template = ServiceTemplate::sunday();
        assert_eq!(headings, template.parts.iter().map(|part| part.title.as_str()).collect::<Vec<_>>());
        let groups = service.items.split(|item| matches!(item.content, ItemContent::Header)).skip(1);
        assert!(groups.into_iter().all(|items| !items.is_empty()));
        let live = repo.resolve_service(&service).unwrap();
        assert!(matches!(live.items.iter().find(|item| !matches!(item.kind, SessionItemKind::Section { .. })).unwrap().kind, SessionItemKind::Image { .. }));
        for item in &live.items {
            if let SessionItemKind::Text { steps, .. } = &item.kind { assert!(!steps.is_empty()); }
        }
        for media in repo.list_media_files().unwrap() {
            let path = media.path.unwrap(); assert!(Path::new(&path).is_file()); assert!(Path::new(&path).is_absolute());
            assert!(media.hash.is_some());
            if path.ends_with(".png") { assert_eq!(image::image_dimensions(path).unwrap(), (1920, 1080)); }
        }
        assert_eq!(repo.list_library(false).unwrap().len(), 3);
        assert_eq!(std::fs::read_dir(dir.join(crate::library::MEDIA_FOLDER)).unwrap().count(), FILES.len());
        assert!(install(&repo, &dir, now).unwrap().is_none());
        assert_eq!(repo.list_services().unwrap().len(), 1);
        let countdown = service.items.iter().find(|item| item.title.as_deref().unwrap_or_default().contains("10-second")).unwrap();
        assert!(matches!(&countdown.content, ItemContent::Media { options: VideoOptions { volume: 0, .. }, .. }));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_demo_date_is_the_next_sunday_at_ten() {
        let now = crate::now_ms();
        let next = Local.timestamp_millis_opt(next_sunday(now).unwrap()).single().unwrap();
        use chrono::Timelike;
        assert_eq!(next.weekday(), chrono::Weekday::Sun);
        assert_eq!((next.hour(), next.minute()), (10, 0));
        assert!(next.timestamp_millis() >= now);
        assert!(next.timestamp_millis() - now <= 8 * 86_400_000);
    }
}
