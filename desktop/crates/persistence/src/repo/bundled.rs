use anyhow::Result;
use protocol::model::{Author, AuthorRole, Credits, Section, SectionKind, Song, SongVersion};
use serde::Deserialize;

use super::Repository;

const SONGBOOK: &str = "Public domain hymns";

#[derive(Deserialize)]
struct Hymn {
    title: String,
    author: String,
    year: u16,
    number: String,
    verses: Vec<String>,
    #[serde(default)]
    chorus: Option<String>,
}

fn slug(title: &str) -> String {
    let dashed: String = title.chars().map(|c| if c.is_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    dashed.split('-').filter(|part| !part.is_empty()).collect::<Vec<_>>().join("-")
}

fn song(hymn: Hymn) -> Song {
    let id = format!("hymn-{}", slug(&hymn.title));
    let mut sections: Vec<Section> = hymn
        .verses
        .iter()
        .enumerate()
        .map(|(i, lyrics)| Section { id: format!("v{}", i + 1), kind: SectionKind::Verse, number: Some(i as u32 + 1), name: None, color: None, lyrics: lyrics.clone() })
        .collect();
    let mut arrangement = Vec::new();
    for section in &sections {
        arrangement.push(section.id.clone());
        if hymn.chorus.is_some() {
            arrangement.push("c".to_string());
        }
    }
    if let Some(chorus) = hymn.chorus {
        sections.push(Section { id: "c".into(), kind: SectionKind::Chorus, number: None, name: None, color: None, lyrics: chorus });
    }
    let credits = Credits {
        authors: vec![Author { name: hymn.author, role: Some(AuthorRole::Words) }],
        copyright: Some("Public domain".into()),
        year: Some(hymn.year),
        songbook: Some(SONGBOOK.into()),
        number: Some(hymn.number),
        ..Credits::default()
    };
    let current = SongVersion { id: format!("{id}-1"), number: 1, sections, arrangement, background: None, cues: Vec::new(), look: None };
    Song { id, title: hymn.title, archived: false, credits, key: None, tags: vec!["hymn".into()], current }
}

pub fn bundled_hymns() -> Result<Vec<Song>> {
    let hymns: Vec<Hymn> = serde_json::from_str(include_str!("../../../../fixtures/hymns.json"))?;
    Ok(hymns.into_iter().map(song).collect())
}

impl Repository {
    pub fn add_bundled_hymns(&self, now_ms: i64) -> Result<usize> {
        self.atomic(|| {
            let mut added = 0;
            for hymn in bundled_hymns()? {
                if self.song(&hymn.id)?.is_none() {
                    self.insert_song(&hymn, now_ms)?;
                    added += 1;
                }
            }
            Ok(added)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_hymn_is_a_complete_song_with_a_number_and_stable_ids() {
        let songs = bundled_hymns().unwrap();
        assert!(songs.len() >= 25);
        let ids: HashSet<_> = songs.iter().map(|s| s.id.clone()).collect();
        assert_eq!(ids.len(), songs.len());
        for song in &songs {
            assert!(!song.current.arrangement.is_empty(), "{}", song.title);
            assert!(song.current.arrangement.iter().all(|id| song.current.section(id).is_some()));
            assert!(song.current.sections.iter().all(|s| !s.slides().is_empty()));
            assert!(song.credits.number.is_some() && song.credits.year.is_some());
        }
        let grace = songs.iter().find(|s| s.title == "Amazing Grace").unwrap();
        assert_eq!(grace.id, "hymn-amazing-grace");
        assert_eq!(grace.current.arrangement, vec!["v1", "v2", "v3", "v4"]);
        let blessed = songs.iter().find(|s| s.title == "Blessed Assurance").unwrap();
        assert_eq!(blessed.current.arrangement, vec!["v1", "c", "v2", "c", "v3", "c"]);
    }

    #[test]
    fn adding_twice_adds_nothing_and_a_deleted_hymn_stays_deleted() {
        let repo = Repository::new(":memory:").unwrap();
        let first = repo.add_bundled_hymns(1).unwrap();
        assert!(first >= 25);
        assert_eq!(repo.add_bundled_hymns(2).unwrap(), 0);
        let mut grace = repo.song("hymn-amazing-grace").unwrap().unwrap();
        grace.archived = true;
        repo.save_song(&grace, 3).unwrap();
        assert_eq!(repo.add_bundled_hymns(4).unwrap(), 0);
        assert_eq!(repo.list_library(false).unwrap().len(), first - 1);
    }
}
