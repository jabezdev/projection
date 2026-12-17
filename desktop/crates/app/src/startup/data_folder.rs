use std::error::Error;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::Manager;

use super::StartupNotice;
use crate::commands::DataLocation;

pub(super) fn prepare(app: &tauri::App) -> Result<(PathBuf, Vec<StartupNotice>), Box<dyn Error>> {
    let default_dir = app.path().app_data_dir()?;
    let location = crate::settings::locate(default_dir.clone());
    std::fs::create_dir_all(&location.dir)?;
    let mut notices = Vec::new();
    if let Some(warning) = location.warning {
        notices.push(StartupNotice::new("The data folder was not found", warning, "Connect the drive and restart PALTO to see your own services again, or choose another folder in Settings, System, Data folder."));
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    match interchange::apply_restore(&location.dir, now) {
        Ok(Some(applied)) => {
            log::info!("Restored the backup made {}; the previous library is in {}", applied.created, applied.snapshot.display());
            notices.push(StartupNotice::new(
                "Backup restored",
                format!("Your library, services and settings now match the backup made {}. The library you had before was kept in {}.", applied.created, applied.snapshot.display()),
                "Check the Library for files marked missing: backups hold the list of media, not the files. Use Find them in a folder to link them again.",
            ));
        }
        Ok(None) => {}
        Err(e) => {
            log::error!("Restoring the backup failed: {e:#}");
            notices.push(StartupNotice::new("The backup could not be restored", format!("PALTO kept your current library. {e:#}"), "Try the restore again, or pick another backup in Settings, System."));
        }
    }
    app.manage(DataLocation { default_dir, source: location.source });
    Ok((location.dir, notices))
}
