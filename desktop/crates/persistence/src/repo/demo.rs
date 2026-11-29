use anyhow::Result;
use protocol::model::{MediaFile, Service, Song};
use protocol::sync::RecordKind;

use super::Repository;

const STATUS: &str = "bundled_demo";
const SERVICE: &str = "bundled_demo_service";

pub struct DemoBundle {
    pub service: Service,
    pub songs: Vec<Song>,
    pub media: Vec<MediaFile>,
}

impl Repository {
    /// Prepare assets only for a new library. A failed preparation can be retried;
    /// an installed or intentionally skipped demo is never recreated.
    pub fn seed_demo_bundle(&self, now_ms: i64, prepare: impl FnOnce() -> Result<DemoBundle>) -> Result<Option<String>> {
        match self.meta(STATUS)?.as_deref() {
            Some("installed" | "skipped") => return Ok(None),
            Some("pending") => {},
            _ => {
                let populated: bool = self.conn.query_row(
                    "SELECT EXISTS(SELECT 1 FROM service UNION ALL SELECT 1 FROM song UNION ALL SELECT 1 FROM media_file UNION ALL SELECT 1 FROM service_template)",
                    [], |row| row.get(0),
                )?;
                if populated || self.meta("templates_seeded")?.is_some() {
                    self.set_meta(STATUS, "skipped")?;
                    return Ok(None);
                }
                self.set_meta(STATUS, "pending")?;
            }
        }
        self.add_demo_bundle(now_ms, prepare).map(|service| Some(service.id))
    }

    /// Explicitly add the bundled demo to any library without replacing user data.
    pub fn add_demo_bundle(&self, now_ms: i64, prepare: impl FnOnce() -> Result<DemoBundle>) -> Result<Service> {
        if let Some(id) = self.meta(SERVICE)? {
            if let Some(service) = self.service(&id)? { return Ok(service); }
        }
        let bundle = prepare()?;
        self.atomic(|| {
            for media in &bundle.media { self.save_media_file(media)?; }
            for song in &bundle.songs { self.insert_song(song, now_ms)?; }
            self.write_service(&bundle.service, None, now_ms)?;
            self.mark_dirty(RecordKind::Service, &bundle.service.id)?;
            self.set_meta(STATUS, "installed")?;
            self.set_meta(SERVICE, &bundle.service.id)?;
            Ok(bundle.service)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::tests::{grace, service, song_item};

    fn bundle() -> DemoBundle {
        let song = grace();
        let service = service("Demo Sunday Service", 1, vec![song_item(&song)]);
        DemoBundle { service, songs: vec![song], media: vec![] }
    }

    #[test]
    fn a_fresh_library_is_seeded_once_and_uses_normal_library_records() {
        let repo = Repository::new(":memory:").unwrap();
        let id = repo.seed_demo_bundle(0, || Ok(bundle())).unwrap().unwrap();
        assert_eq!(repo.list_services().unwrap().len(), 1);
        assert_eq!(repo.list_library(true).unwrap().len(), 1);
        assert_eq!(repo.dirty_records().unwrap().len(), 2, "song references sync with the service");
        repo.delete_service(&id).unwrap();
        assert!(repo.seed_demo_bundle(1, || panic!("deleted demos stay deleted")).unwrap().is_none());
        assert!(repo.list_services().unwrap().is_empty());
    }

    #[test]
    fn existing_libraries_including_emptied_older_installs_are_left_alone() {
        for content in [false, true] {
            let repo = Repository::new(":memory:").unwrap();
            if content { repo.save_service(&bundle().service, 0).unwrap(); }
            else { repo.seed_default_template(0).unwrap(); repo.delete_template("sunday").unwrap(); }
            assert!(repo.seed_demo_bundle(1, || panic!("existing installation")).unwrap().is_none());
            assert!(repo.list_library(true).unwrap().is_empty());
        }
    }

    #[test]
    fn a_failed_asset_install_can_be_retried_after_normal_template_setup() {
        let repo = Repository::new(":memory:").unwrap();
        assert!(repo.seed_demo_bundle(0, || anyhow::bail!("disk full")).is_err());
        repo.seed_default_template(0).unwrap();
        assert!(repo.seed_demo_bundle(1, || Ok(bundle())).unwrap().is_some());
        assert_eq!(repo.list_services().unwrap().len(), 1);
    }

    #[test]
    fn database_writes_roll_back_if_a_demo_record_is_invalid() {
        let repo = Repository::new(":memory:").unwrap();
        let mut invalid = bundle();
        invalid.songs.push(invalid.songs[0].clone());
        assert!(repo.seed_demo_bundle(0, || Ok(invalid)).is_err());
        assert!(repo.list_library(true).unwrap().is_empty());
        assert!(repo.list_services().unwrap().is_empty());
        assert!(repo.seed_demo_bundle(1, || Ok(bundle())).unwrap().is_some());
    }

    #[test]
    fn an_existing_install_can_add_the_demo_explicitly_without_duplicates_or_overwrites() {
        let repo = Repository::new(":memory:").unwrap();
        let existing = service("My service", 1, vec![]);
        repo.save_service(&existing, 0).unwrap();
        repo.seed_default_template(0).unwrap();
        assert!(repo.seed_demo_bundle(0, || panic!("not a new install")).unwrap().is_none());
        let demo = repo.add_demo_bundle(1, || Ok(bundle())).unwrap();
        assert_eq!(repo.service(&existing.id).unwrap().unwrap(), existing);
        assert_eq!(repo.list_services().unwrap().len(), 2);
        assert_eq!(repo.add_demo_bundle(2, || panic!("reuse the existing demo")).unwrap(), demo);
        repo.delete_service(&demo.id).unwrap();
        assert!(repo.seed_demo_bundle(3, || panic!("no automatic restore")).unwrap().is_none());
        assert_ne!(repo.add_demo_bundle(4, || Ok(bundle())).unwrap().id, demo.id);
    }
}
