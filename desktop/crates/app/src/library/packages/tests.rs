use super::*;
use persistence::Repository;
use protocol::model::{new_id, ItemContent, MediaFile, MediaKind, Service, ServiceItem, SongItem, Theme};

fn folder() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("palto-package-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn source_library(dir: &std::path::Path) -> (Repository, Service) {
    let repo = Repository::new(":memory:").unwrap();
    let song = interchange::plain_text("Title: Grace\n\nVerse 1\nAmazing grace\n\nChorus\nSing", "x").into_song().unwrap();
    repo.insert_song(&song, 1).unwrap();
    let clip = dir.join("clip.mp4");
    std::fs::write(&clip, b"clip bytes").unwrap();
    let media = MediaFile { id: new_id(), title: "Clip".into(), kind: MediaKind::Video, hash: None, path: Some(clip.to_string_lossy().into_owned()), tags: Vec::new(), defaults: None };
    repo.save_media_file(&media).unwrap();
    let item = |content| ServiceItem { id: new_id(), title: None, notes: None, background: None, content };
    let service = Service {
        id: new_id(),
        scheduled_at_ms: 9,
        title: "Sunday".into(),
        leader: None,
        notes: None,
        ended_at_ms: Some(1),
        items: vec![
            item(ItemContent::Song(SongItem { song_id: song.id.clone(), version_id: None, key: None, arrangement: None, cues: None })),
            item(ItemContent::Media { media_id: media.id.clone(), options: Default::default() }),
            item(ItemContent::Scripture { reference: "John 3:16".into(), translation: "KJV".into(), parallel: None, look: None }),
        ],
    };
    repo.save_service(&service, 2).unwrap();
    (repo, service)
}

#[test]
fn a_service_moves_to_another_library_with_its_songs_and_media() {
    let (from, to) = (folder(), folder());
    let (source, service) = source_library(&from);
    let package = from.join("sunday.paltoservice");
    let summary = export(&source, &[], &service.id, true, &package, "now").unwrap();
    assert_eq!((summary.songs, summary.media), (1, 1));

    let target = Repository::new(":memory:").unwrap();
    let report = import(&target, &[], &to, &package, 5).unwrap();
    assert_eq!((report.songs_added, report.media_added, report.songs_reused), (1, 1, 0));
    let imported = target.service(&report.service_id).unwrap().unwrap();
    assert_ne!(imported.id, service.id);
    assert_eq!(imported.ended_at_ms, None);
    let live = target.resolve_service(&imported).unwrap();
    assert!(matches!(&live.items[1].kind, protocol::SessionItemKind::Video { path, .. } if std::fs::read(path).unwrap() == b"clip bytes"));
    assert_eq!(live.items[0].song.as_ref().unwrap().title, "Grace");
    assert!(matches!(imported.items[2].content, ItemContent::Scripture { .. }));

    let again = import(&target, &[], &to, &package, 6).unwrap();
    assert_eq!((again.songs_added, again.songs_reused, again.media_added, again.media_reused), (0, 1, 0, 1));
    assert_eq!(target.list_library(false).unwrap().len(), 1);
    assert_eq!(target.list_media_files().unwrap().len(), 1);
    assert_eq!(target.list_services().unwrap().len(), 2);
    for dir in [from, to] {
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn a_package_without_media_lists_what_is_missing() {
    let (from, to) = (folder(), folder());
    let (source, service) = source_library(&from);
    let package = from.join("light.paltoservice");
    export(&source, &[], &service.id, false, &package, "now").unwrap();
    let target = Repository::new(":memory:").unwrap();
    let report = import(&target, &[], &to, &package, 5).unwrap();
    assert_eq!(report.media_missing, ["Clip"]);
    assert_eq!(report.media_added, 0);
    let imported = target.service(&report.service_id).unwrap().unwrap();
    assert!(matches!(imported.items[1].content, ItemContent::Text { .. }));
    for dir in [from, to] {
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn themes_used_by_cues_travel_and_a_known_theme_is_reused() {
    let (from, to) = (folder(), folder());
    let (source, mut service) = source_library(&from);
    let theme = Theme { id: "t1".into(), name: "Bold".into(), motion: None };
    let ItemContent::Song(entry) = &mut service.items[0].content else { panic!("song") };
    entry.cues = Some(vec![protocol::model::EmphasisCue { id: "c1".into(), theme_id: "t1".into(), fields: Default::default(), auto_out_ms: None, section_id: None, slide: 0, timing: Default::default() }]);
    source.save_service(&service, 3).unwrap();
    let package = from.join("themed.paltoservice");
    export(&source, std::slice::from_ref(&theme), &service.id, true, &package, "now").unwrap();
    let target = Repository::new(":memory:").unwrap();
    let report = import(&target, std::slice::from_ref(&theme), &to, &package, 5).unwrap();
    assert!(report.themes.is_empty());
    let imported = target.service(&report.service_id).unwrap().unwrap();
    let ItemContent::Song(entry) = &imported.items[0].content else { panic!("song") };
    assert_eq!(entry.cues.as_ref().unwrap()[0].theme_id, "t1");
    let other = import(&target, &[], &to, &package, 6).unwrap();
    assert_eq!(other.themes.len(), 1);
    for dir in [from, to] {
        std::fs::remove_dir_all(dir).unwrap();
    }
}
