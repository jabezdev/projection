use anyhow::Result;
use protocol::model::{MediaFile, Service, Song};
use protocol::sync::RecordKind;

use super::Repository;

impl Repository {
    pub fn insert_songs(&self, songs: &[Song], now_ms: i64) -> Result<()> {
        self.atomic(|| songs.iter().try_for_each(|song| self.insert_song(song, now_ms)))
    }

    pub fn import_records(&self, media: &[MediaFile], songs: &[Song], service: &Service, now_ms: i64) -> Result<()> {
        self.atomic(|| {
            for file in media {
                self.save_media_file(file)?;
            }
            for song in songs {
                self.insert_song(song, now_ms)?;
            }
            self.write_service(service, None, now_ms)?;
            self.mark_dirty(RecordKind::Service, &service.id)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::tests::{grace, service, song_item};

    #[test]
    fn imported_records_are_saved_together_and_marked_for_sync() {
        let repo = Repository::new(":memory:").unwrap();
        let song = grace();
        let service = service("Imported", 1, vec![song_item(&song)]);
        repo.import_records(&[], std::slice::from_ref(&song), &service, 5).unwrap();
        assert_eq!(repo.service(&service.id).unwrap().unwrap().title, "Imported");
        assert_eq!(repo.list_library(false).unwrap().len(), 1);
        assert_eq!(repo.dirty_records().unwrap().len(), 2);
        assert!(repo.import_records(&[], &[song], &service, 6).is_err(), "a repeated song id rolls everything back");
        assert_eq!(repo.list_services().unwrap().len(), 1);
    }

    #[test]
    fn a_batch_of_songs_is_all_or_nothing() {
        let repo = Repository::new(":memory:").unwrap();
        let song = grace();
        assert!(repo.insert_songs(&[song.clone(), song], 1).is_err());
        assert!(repo.list_library(true).unwrap().is_empty());
    }
}
