use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::settings::{load_or_set_aside, write_atomic};

pub const FILE: &str = "profiles.json";
pub const FOLDER: &str = "profiles";
pub const DEFAULT_ID: &str = "default";
pub const DEFAULT_NAME: &str = "Main";
const MAX_NAME: usize = 40;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Registry {
    pub active: String,
    pub profiles: Vec<Profile>,
}

impl Registry {
    pub fn load(base: &Path, now_ms: i64) -> Self {
        load_or_set_aside::<Registry>(&base.join(FILE), now_ms).value.tidy()
    }

    pub fn save(&self, base: &Path) -> Result<(), String> {
        write_atomic(&base.join(FILE), self).map_err(|e| format!("Saving the profile list: {e}"))
    }

    fn tidy(mut self) -> Self {
        self.profiles.retain(|p| p.id != DEFAULT_ID && !p.id.is_empty());
        if self.active != DEFAULT_ID && !self.profiles.iter().any(|p| p.id == self.active) {
            self.active = DEFAULT_ID.into();
        }
        if self.active.is_empty() {
            self.active = DEFAULT_ID.into();
        }
        self
    }

    pub fn find(&self, wanted: &str) -> Option<String> {
        let wanted = wanted.trim();
        if wanted.eq_ignore_ascii_case(DEFAULT_ID) || wanted.eq_ignore_ascii_case(DEFAULT_NAME) {
            return Some(DEFAULT_ID.into());
        }
        self.profiles.iter().find(|p| p.id == wanted || p.name.eq_ignore_ascii_case(wanted)).map(|p| p.id.clone())
    }

    pub fn name_of(&self, id: &str) -> String {
        if id == DEFAULT_ID { return DEFAULT_NAME.into(); }
        self.profiles.iter().find(|p| p.id == id).map(|p| p.name.clone()).unwrap_or_else(|| DEFAULT_NAME.into())
    }

    pub fn create(&mut self, name: &str) -> Result<Profile, String> {
        let name = clean_name(name)?;
        if self.find(&name).is_some() {
            return Err(format!("A profile called {name} already exists. Choose another name."));
        }
        let profile = Profile { id: self.free_id(&name), name };
        self.profiles.push(profile.clone());
        Ok(profile)
    }

    pub fn rename(&mut self, id: &str, name: &str) -> Result<(), String> {
        let name = clean_name(name)?;
        if self.find(&name).is_some_and(|other| other != id) {
            return Err(format!("A profile called {name} already exists. Choose another name."));
        }
        let profile = self.profiles.iter_mut().find(|p| p.id == id).ok_or("The Main profile keeps its name.")?;
        profile.name = name;
        Ok(())
    }

    pub fn remove(&mut self, id: &str) -> Result<(), String> {
        if id == DEFAULT_ID { return Err("The Main profile cannot be deleted.".into()); }
        if id == self.active { return Err("Switch to another profile before deleting this one.".into()); }
        let before = self.profiles.len();
        self.profiles.retain(|p| p.id != id);
        if self.profiles.len() == before { return Err("That profile no longer exists.".into()); }
        Ok(())
    }

    fn free_id(&self, name: &str) -> String {
        let base = slug(name);
        let taken = |id: &str| id == DEFAULT_ID || self.profiles.iter().any(|p| p.id == id);
        if !taken(&base) { return base; }
        (2..).map(|n| format!("{base}-{n}")).find(|id| !taken(id)).expect("unbounded range")
    }
}

pub fn clean_name(name: &str) -> Result<String, String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() { return Err("Give the profile a name.".into()); }
    if name.chars().count() > MAX_NAME { return Err(format!("Use at most {MAX_NAME} characters for the name.")); }
    Ok(name)
}

pub fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() { out.push(c.to_ascii_lowercase()); }
        else if !out.ends_with('-') && !out.is_empty() { out.push('-'); }
    }
    let out = out.trim_end_matches('-').to_string();
    if out.is_empty() { "profile".into() } else { out }
}

pub fn dir_for(base: &Path, id: &str) -> PathBuf {
    if id == DEFAULT_ID { base.to_path_buf() } else { base.join(FOLDER).join(id) }
}

pub fn profile_arg(args: impl IntoIterator<Item = String>) -> Option<String> {
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if let Some(value) = arg.strip_prefix("--profile=") { return Some(value.to_string()).filter(|v| !v.is_empty()); }
        if arg == "--profile" { return args.next().filter(|v| !v.is_empty()); }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry() -> Registry {
        Registry { active: DEFAULT_ID.into(), profiles: Vec::new() }
    }

    #[test]
    fn names_become_unique_folder_ids() {
        let mut list = registry();
        assert_eq!(list.create("Youth Room").unwrap().id, "youth-room");
        assert_eq!(list.create("youth  room").unwrap_err(), "A profile called youth room already exists. Choose another name.");
        assert_eq!(list.create("Youth-Room!").unwrap().id, "youth-room-2");
        assert_eq!(list.create("日本").unwrap().id, "profile");
        assert_eq!(list.create("Default").unwrap_err(), "A profile called Default already exists. Choose another name.");
    }

    #[test]
    fn the_main_profile_is_the_data_folder_itself() {
        let base = Path::new("data");
        assert_eq!(dir_for(base, DEFAULT_ID), PathBuf::from("data"));
        assert_eq!(dir_for(base, "youth"), PathBuf::from("data").join("profiles").join("youth"));
    }

    #[test]
    fn a_profile_is_found_by_id_or_name_without_case() {
        let mut list = registry();
        list.create("Youth Room").unwrap();
        assert_eq!(list.find("YOUTH ROOM").as_deref(), Some("youth-room"));
        assert_eq!(list.find("youth-room").as_deref(), Some("youth-room"));
        assert_eq!(list.find("main").as_deref(), Some(DEFAULT_ID));
        assert_eq!(list.find("nobody"), None);
    }

    #[test]
    fn removing_and_renaming_follow_the_rules() {
        let mut list = registry();
        let youth = list.create("Youth").unwrap();
        list.create("Kids").unwrap();
        assert!(list.rename("kids", "Youth").is_err());
        list.rename("kids", "Children").unwrap();
        assert_eq!(list.name_of("kids"), "Children");
        assert!(list.remove(DEFAULT_ID).is_err());
        list.active = youth.id.clone();
        assert!(list.remove(&youth.id).is_err());
        list.remove("kids").unwrap();
        assert!(list.remove("kids").is_err());
    }

    #[test]
    fn a_saved_list_that_points_nowhere_falls_back_to_main() {
        let tidy = Registry { active: "gone".into(), profiles: vec![Profile { id: DEFAULT_ID.into(), name: "x".into() }] }.tidy();
        assert_eq!(tidy, registry());
    }

    #[test]
    fn the_command_line_can_name_a_profile() {
        let args = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(profile_arg(args(&["palto.exe", "--profile=Youth"])).as_deref(), Some("Youth"));
        assert_eq!(profile_arg(args(&["palto.exe", "--profile", "Youth Room"])).as_deref(), Some("Youth Room"));
        assert_eq!(profile_arg(args(&["palto.exe", "--profile="])), None);
        assert_eq!(profile_arg(args(&["palto.exe"])), None);
    }

    #[test]
    fn the_list_survives_a_restart_and_a_broken_file_is_kept_aside() {
        let dir = std::env::temp_dir().join(format!("palto-profiles-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut list = registry();
        list.create("Youth").unwrap();
        list.active = "youth".into();
        list.save(&dir).unwrap();
        assert_eq!(Registry::load(&dir, 1), list);
        std::fs::write(dir.join(FILE), "not json").unwrap();
        assert_eq!(Registry::load(&dir, 2), registry());
        assert!(dir.join("profiles.invalid-2.json").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
