use std::cmp::Reverse;

use semver::Version;
use tauri::Manager;

use super::updates::Updates;
use crate::settings::ConfigStore;

pub const RELEASES: &str = "https://github.com/jabezdev/projection/releases";

pub fn manifest_url(beta: bool) -> String {
    if beta {
        format!("{RELEASES}/download/beta/latest.json")
    } else {
        format!("{RELEASES}/latest/download/latest.json")
    }
}

pub fn is_beta_version(version: &str) -> bool {
    Version::parse(version).is_ok_and(|v| !v.pre.is_empty())
}

pub fn newest_first(versions: &mut [String]) {
    versions.sort_by_key(|v| Reverse(Version::parse(v).unwrap_or_else(|_| Version::new(0, 0, 0))));
}

pub fn is_older(version: &str, current: &str) -> bool {
    matches!((Version::parse(version), Version::parse(current)), (Ok(a), Ok(b)) if a < b)
}

#[tauri::command]
pub fn get_beta_updates(config: tauri::State<ConfigStore>) -> bool {
    config.get().beta_updates
}

#[tauri::command]
pub fn set_beta_updates(app: tauri::AppHandle, config: tauri::State<ConfigStore>, enabled: bool) -> Result<(), String> {
    config.update(|c| c.beta_updates = enabled)?;
    log::info!("Beta updates {}", if enabled { "on" } else { "off" });
    app.state::<Updates>().channel_changed(&app, enabled);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_stays_on_the_latest_release_manifest() {
        assert_eq!(manifest_url(false), "https://github.com/jabezdev/projection/releases/latest/download/latest.json");
        assert_eq!(manifest_url(true), "https://github.com/jabezdev/projection/releases/download/beta/latest.json");
    }

    #[test]
    fn a_stable_release_outranks_its_own_betas() {
        let mut versions = vec!["0.6.0-beta.2".to_string(), "0.5.0".to_string(), "0.6.0".to_string(), "0.6.0-beta.10".to_string(), "0.6.0-beta.1".to_string()];
        newest_first(&mut versions);
        assert_eq!(versions, ["0.6.0", "0.6.0-beta.10", "0.6.0-beta.2", "0.6.0-beta.1", "0.5.0"]);
        assert!(is_older("0.6.0-beta.2", "0.6.0"));
        assert!(!is_older("0.6.0", "0.6.0-beta.2"));
        assert!(is_beta_version("0.6.0-beta.1"));
        assert!(!is_beta_version("0.6.0"));
    }
}
