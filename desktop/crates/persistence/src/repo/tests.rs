use protocol::model::{
    new_id, ChordMark, EndSlide, EndSlideKind, Entry, ItemContent, LyricTiming, MediaFile, MediaKind, NamedArrangement, Section, SectionKind, SectionPatch, Service, ServiceItem, Song, SongAudio, SongItem, SongMusic, SongVersion, TitleSlide,
};
use protocol::{CaptureKind, CaptureOptions, CaptureSource, SessionItemKind};

use super::Repository;

pub(super) const DAY: i64 = 86_400_000;
pub(super) const NOV_1: i64 = 1_793_491_200_000;

pub(super) fn section(id: &str, kind: SectionKind, lyrics: &str) -> Section {
    Section { id: id.into(), kind, lyrics: lyrics.into(), ..Default::default() }
}

pub(super) fn grace() -> Song {
    let current = SongVersion {
        id: new_id(),
        number: 1,
        sections: vec![section("v", SectionKind::Verse, "line a\n\nline b"), section("c", SectionKind::Chorus, "how sweet")],
        arrangement: vec!["v".into(), "c".into(), "c".into()],
        ..Default::default()
    };
    Song { id: new_id(), title: "Amazing Grace".into(), current, ..Default::default() }
}

pub(super) fn item(content: ItemContent) -> ServiceItem {
    ServiceItem { id: new_id(), title: None, notes: None, background: None, content }
}

pub(super) fn song_item(song: &Song) -> ServiceItem {
    item(ItemContent::Song(SongItem { song_id: song.id.clone(), ..Default::default() }))
}

pub(super) fn service(title: &str, scheduled_at_ms: i64, items: Vec<ServiceItem>) -> Service {
    Service { id: new_id(), scheduled_at_ms, title: title.into(), leader: None, notes: None, ended_at_ms: None, items }
}

pub(super) fn song_of(item: &ServiceItem) -> &SongItem {
    let ItemContent::Song(song) = &item.content else { panic!("not a song: {item:?}") };
    song
}

pub(super) fn chorus_in(repo: &Repository, service: &Service) -> String {
    let live = repo.resolve_service(&repo.service(&service.id).unwrap().unwrap()).unwrap();
    live.items[0].song.as_ref().unwrap().sections[1].lyrics.clone()
}

#[test]
fn backups_hold_every_service_and_song() {
    let dir = std::env::temp_dir().join(format!("palto-backup-{}", new_id()));
    std::fs::create_dir_all(&dir).unwrap();
    let repo = Repository::new(dir.join("app.db")).unwrap();
    let song = grace();
    repo.insert_song(&song, 1).unwrap();
    repo.save_service(&service("Sunday", NOV_1, vec![song_item(&song)]), 1).unwrap();
    repo.backup_to(&dir.join("copy.db")).unwrap();
    let restored = Repository::new(dir.join("copy.db")).unwrap();
    assert_eq!(restored.list_services().unwrap()[0].title, "Sunday");
    assert_eq!(restored.list_library(false).unwrap().len(), 1);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn library_fixes_reach_upcoming_services_but_not_past_ones() {
    let repo = Repository::new(":memory:").unwrap();
    let song = grace();
    repo.insert_song(&song, 1).unwrap();
    let past = service("Last week", NOV_1, vec![song_item(&song)]);
    let upcoming = service("Next week", NOV_1 + 14 * DAY, vec![song_item(&song)]);
    repo.save_service(&past, 1).unwrap();
    repo.save_service(&upcoming, 1).unwrap();
    assert_eq!(repo.freeze_past_services(NOV_1 + 7 * DAY).unwrap(), 1);

    let mut sections = song.current.sections.clone();
    sections[1].lyrics = "fixed typo".into();
    let fixed = repo.edit_song_content(&song.id, SongVersion { sections: sections.clone(), ..song.current.clone() }, 2).unwrap();
    assert_eq!(fixed.number, 2, "version 1 is pinned by last week");
    assert_eq!(chorus_in(&repo, &past), "how sweet");
    assert_eq!(chorus_in(&repo, &upcoming), "fixed typo");

    sections[1].lyrics = "fixed twice".into();
    let again = repo.edit_song_content(&song.id, SongVersion { sections, ..song.current.clone() }, 3).unwrap();
    assert_eq!((again.id.as_str(), again.number), (fixed.id.as_str(), 2), "unpinned versions change in place");
    assert_eq!(repo.freeze_past_services(NOV_1 + 7 * DAY).unwrap(), 0, "frozen once");
}

#[test]
fn ending_a_service_pins_its_songs_and_archived_songs_still_resolve() {
    let repo = Repository::new(":memory:").unwrap();
    let mut song = grace();
    repo.insert_song(&song, 1).unwrap();
    let sunday = service("Sunday", NOV_1, vec![song_item(&song)]);
    repo.save_service(&sunday, 1).unwrap();
    repo.end_service(&sunday.id, NOV_1 + 3_600_000).unwrap();
    let ended = repo.service(&sunday.id).unwrap().unwrap();
    assert_eq!(ended.ended_at_ms, Some(NOV_1 + 3_600_000));
    assert_eq!(song_of(&ended.items[0]).version_id.as_deref(), Some(song.current.id.as_str()));
    repo.save_service(&sunday, 2).unwrap();
    assert_eq!(song_of(&repo.service(&sunday.id).unwrap().unwrap().items[0]).version_id.as_deref(), Some(song.current.id.as_str()), "a stale copy cannot unpin a past service");

    song.archived = true;
    repo.update_song_details(&song, 2).unwrap();
    assert!(repo.list_library(false).unwrap().is_empty());
    assert_eq!(repo.list_library(true).unwrap().len(), 1);
    assert_eq!(chorus_in(&repo, &sunday), "how sweet");
    assert!(repo.delete_service(&sunday.id).unwrap());
    assert!(repo.service(&sunday.id).unwrap().is_none());
}

#[test]
fn services_resolve_variations_media_and_device_bindings() {
    let repo = Repository::new(":memory:").unwrap();
    let song = grace();
    repo.insert_song(&song, 1).unwrap();
    let clip = MediaFile { id: new_id(), title: "Welcome".into(), kind: MediaKind::Video, hash: None, path: Some("/media/welcome.mp4".into()), tags: Vec::new(), defaults: None };
    repo.save_media_file(&clip).unwrap();
    let varied = item(ItemContent::Song(SongItem {
        song_id: song.id.clone(),
        version_id: None,
        key: Some("G".into()),
        arrangement: Some(vec![
            Entry { id: "e1".into(), section_id: Some("c".into()), variation: SectionPatch { lyrics: Some("softly\n\nagain".into()), ..Default::default() } },
            Entry { id: "e2".into(), section_id: None, variation: SectionPatch { kind: Some(SectionKind::Tag), lyrics: Some("amen".into()), ..Default::default() } },
        ]),
        ..Default::default()
    }));
    let capture = CaptureSource { kind: CaptureKind::Screen, id: "1".into(), name: "Main".into() };
    let mut video = item(ItemContent::Media { media_id: clip.id.clone(), options: Default::default() });
    video.background = Some("shader:aurora".into());
    let sunday = service("Sunday", NOV_1, vec![varied, video, item(ItemContent::Capture { options: CaptureOptions::default(), source: Some(capture), inputs: vec![] }), item(ItemContent::Header)]);
    repo.save_service(&sunday, 1).unwrap();

    let loaded = repo.service(&sunday.id).unwrap().unwrap();
    assert_eq!(loaded, sunday, "device-only fields come back on this machine");
    let bodies: Vec<String> = repo.conn.prepare("SELECT body FROM service_item").unwrap().query_map([], |row| row.get(0)).unwrap().map(Result::unwrap).collect();
    assert!(bodies.iter().all(|b| !b.contains("Main")), "capture sources stay out of the shared item");
    let live = repo.resolve_service(&loaded).unwrap();
    assert_eq!(live.items[0].title.as_deref(), Some("Amazing Grace"));
    assert_eq!(live.items[0].kind, SessionItemKind::text(vec!["softly".into(), "again".into(), "amen".into()]));
    assert_eq!(live.items[1].kind, SessionItemKind::Video { path: "/media/welcome.mp4".into(), options: Default::default() });
    assert_eq!(live.items[1].background.as_deref(), Some("shader:aurora"));
    assert!(matches!(&live.items[2].kind, SessionItemKind::Capture { source, .. } if source.name == "Main"));
    assert_eq!(live.items[3].kind, SessionItemKind::Section {});

    assert_eq!(repo.relink_media_path("/media/welcome.mp4", "/new/welcome.mp4").unwrap(), 1);
    assert_eq!(repo.media_file_at("/new/welcome.mp4").unwrap().unwrap().id, clip.id);
    assert!(repo.delete_media_file(&clip.id).unwrap());
    assert_eq!(repo.resolve_service(&loaded).unwrap().items[1].kind, SessionItemKind::Image { path: String::new(), options: Default::default() }, "a missing file shows nothing");
}

#[test]
fn an_old_database_starts_over_with_the_new_tables() {
    let dir = std::env::temp_dir().join(format!("palto-old-{}", new_id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("app.db");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch("CREATE TABLE schema_migrations (version INTEGER NOT NULL); INSERT INTO schema_migrations VALUES (2);
            CREATE TABLE songs (id INTEGER PRIMARY KEY, title TEXT NOT NULL, lyrics TEXT NOT NULL); INSERT INTO songs(title, lyrics) VALUES ('Old', 'x');").unwrap();
    }
    let repo = Repository::new(&path).unwrap();
    assert!(repo.list_library(true).unwrap().is_empty());
    repo.insert_song(&grace(), 1).unwrap();
    drop(repo);
    assert_eq!(Repository::new(&path).unwrap().list_library(true).unwrap().len(), 1, "reopening keeps the data");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn scripture_items_resolve_to_verse_slides_with_references() {
    use protocol::model::{ItemContent, Service, ServiceItem};
    let repo = Repository::new(":memory:").unwrap();
    let item = |id: &str, reference: &str, translation: &str, parallel: Option<&str>| ServiceItem { id: id.into(), title: None, notes: None, background: None, content: ItemContent::Scripture { reference: reference.into(), translation: translation.into(), parallel: parallel.map(Into::into), look: None } };
    let service = Service { id: "s".into(), scheduled_at_ms: 0, title: "Sunday".into(), leader: None, notes: None, ended_at_ms: None, items: vec![item("a", "Ps 23:1-2", "kjv", Some("adb1905")), item("b", "Nowhere 1:1", "kjv", None)] };
    let live = repo.resolve_service(&service).unwrap();
    let SessionItemKind::Text { steps, parallel, captions, .. } = &live.items[0].kind else { panic!("text slides") };
    assert_eq!(steps.len(), 2);
    assert!(steps[0].starts_with("The LORD is my shepherd"));
    assert!(parallel[0].contains("Panginoon"));
    assert_eq!(captions[1], "Psalms 23:2 (KJV, ADB1905)");
    assert_eq!(live.items[0].title.as_deref(), Some("Psalms 23:1–2 (KJV, ADB1905)"));
    assert!(live.items[1].title.as_deref().unwrap().contains("No book called"));
}

#[test]
fn song_additions_persist_and_resolve() {
    let repo = Repository::new(":memory:").unwrap();
    let track = MediaFile { id: "aud1".into(), title: "Track".into(), kind: MediaKind::Audio, hash: None, path: Some("/media/track.mp3".into()), tags: Vec::new(), defaults: None };
    let verse_bg = MediaFile { id: "bg2".into(), title: "Stars".into(), kind: MediaKind::Image, hash: None, path: Some("/media/stars.png".into()), tags: Vec::new(), defaults: None };
    repo.save_media_file(&track).unwrap();
    repo.save_media_file(&verse_bg).unwrap();

    let v1 = Section {
        id: "v1".into(),
        kind: SectionKind::Verse,
        number: Some(1),
        lyrics: "Amazing [G]grace\nSublime gracia".into(),
        chords: vec![ChordMark { slide: 0, line: 0, column: 8, chord: "G".into() }],
        line_languages: vec!["en".into(), "es".into()],
        notes: Some("Acoustic only".into()),
        slide_notes: vec!["Lead softly".into()],
        background: Some("bg2".into()),
        ..Default::default()
    };
    let c1 = section("c1", SectionKind::Chorus, "How sweet the sound");
    let song = Song {
        id: "rich".into(),
        title: "Amazing Grace".into(),
        notes: Some("Capo 2".into()),
        languages: vec!["en".into(), "es".into()],
        current: SongVersion {
            id: "rv1".into(),
            number: 1,
            sections: vec![v1, c1],
            arrangement: vec!["v1".into()],
            audio: Some(SongAudio { media_id: "aud1".into(), autoplay: true, looping: false, volume: Some(85), follow_lyrics: true }),
            timings: vec![LyricTiming { entry: 0, slide: 0, at_ms: 5_000 }, LyricTiming { entry: 1, slide: 0, at_ms: 15_000 }],
            arrangements: vec![NamedArrangement { id: "short".into(), name: "Short".into(), sections: vec!["v1".into()] }],
            auto_chorus: true,
            title_slide: Some(TitleSlide { enabled: true, subtitle: Some("Hymn".into()), show_credits: false }),
            end_slide: Some(EndSlide { enabled: true, kind: EndSlideKind::Marker, text: Some("* * *".into()) }),
            ..Default::default()
        },
        ..Default::default()
    };
    repo.insert_song(&song, 1).unwrap();
    let loaded = repo.song("rich").unwrap().unwrap();
    assert_eq!(loaded, song);

    let svc = service("Sunday", NOV_1, vec![song_item(&song)]);
    let live = repo.resolve_service(&svc).unwrap();
    let SessionItemKind::Text { steps, line_languages, .. } = &live.items[0].kind else { panic!("text") };
    assert_eq!(steps, &["Amazing Grace\nHymn", "Amazing grace\nSublime gracia", "How sweet the sound", "* * *"]);
    assert_eq!(line_languages[1], vec!["en", "es"]);
    let live_song = live.items[0].song.as_ref().unwrap();
    assert!(live_song.has_title_slide && live_song.has_end_slide);
    assert_eq!(live_song.notes.as_deref(), Some("Capo 2"));
    assert_eq!(live_song.audio.as_ref().unwrap().path, "/media/track.mp3");
    assert_eq!(live_song.step_backgrounds[1].as_deref(), Some("/media/stars.png"));
    assert_eq!(live_song.step_backgrounds[2], None);
    assert_eq!(live_song.step_timings.iter().map(|t| (t.step, t.at_ms)).collect::<Vec<_>>(), [(1, 5_000), (2, 15_000)]);
}

#[test]
fn the_service_key_tempo_and_capo_reach_the_live_song() {
    let repo = Repository::new(":memory:").unwrap();
    let mut song = grace();
    song.key = Some("G".into());
    song.music = Some(SongMusic { capo: Some(2), bpm: Some(72), meter: Some("3/4".into()) });
    repo.insert_song(&song, 1).unwrap();
    assert_eq!(repo.song(&song.id).unwrap().unwrap().music, song.music);

    let mut moved = song_item(&song);
    let ItemContent::Song(content) = &mut moved.content else { panic!("song") };
    content.key = Some("A".into());
    let svc = service("Sunday", NOV_1, vec![song_item(&song), moved]);
    let live = repo.resolve_service(&svc).unwrap();
    let first = live.items[0].song.as_ref().unwrap();
    assert_eq!((first.source_key.as_deref(), first.key.as_deref()), (Some("G"), Some("G")));
    let second = live.items[1].song.as_ref().unwrap();
    assert_eq!((second.source_key.as_deref(), second.key.as_deref()), (Some("G"), Some("A")));
    assert_eq!(second.music, song.music);
}
