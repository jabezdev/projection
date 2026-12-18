use serde::Serialize;
use tauri::Manager;

use super::registry::{dir_for, Registry, DEFAULT_ID, DEFAULT_NAME};
use super::{Profiles, SWITCHED_ENV};
use crate::now_ms;
use crate::output::displays::OutputRoutes;

#[derive(Serialize)]
pub(crate) struct ProfileView {
    id: String,
    name: String,
    current: bool,
    is_default: bool,
}

#[derive(Serialize)]
pub(crate) struct ProfileList {
    current: String,
    profiles: Vec<ProfileView>,
}

fn view(profiles: &Profiles, registry: &Registry) -> ProfileList {
    let main = ProfileView { id: DEFAULT_ID.into(), name: DEFAULT_NAME.into(), current: profiles.current == DEFAULT_ID, is_default: true };
    let others = registry.profiles.iter().map(|p| ProfileView { id: p.id.clone(), name: p.name.clone(), current: p.id == profiles.current, is_default: false });
    ProfileList { current: profiles.current.clone(), profiles: std::iter::once(main).chain(others).collect() }
}

#[tauri::command]
pub(crate) fn list_profiles(profiles: tauri::State<Profiles>) -> ProfileList {
    view(&profiles, &Registry::load(&profiles.base, now_ms()))
}

#[tauri::command]
pub(crate) fn create_profile(profiles: tauri::State<Profiles>, name: String) -> Result<ProfileList, String> {
    let mut registry = Registry::load(&profiles.base, now_ms());
    registry.create(&name)?;
    registry.save(&profiles.base)?;
    Ok(view(&profiles, &registry))
}

#[tauri::command]
pub(crate) fn rename_profile(profiles: tauri::State<Profiles>, id: String, name: String) -> Result<ProfileList, String> {
    let mut registry = Registry::load(&profiles.base, now_ms());
    registry.rename(&id, &name)?;
    registry.save(&profiles.base)?;
    Ok(view(&profiles, &registry))
}

#[tauri::command]
pub(crate) fn delete_profile(profiles: tauri::State<Profiles>, id: String) -> Result<ProfileList, String> {
    let mut registry = Registry::load(&profiles.base, now_ms());
    if id == profiles.current { return Err("Switch to another profile before deleting this one.".into()); }
    registry.remove(&id)?;
    registry.save(&profiles.base)?;
    let dir = dir_for(&profiles.base, &id);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("The profile was removed from the list, but its folder {} could not be deleted: {e}", dir.display()))?;
    }
    log::info!("Deleted profile {id}");
    Ok(view(&profiles, &registry))
}

#[tauri::command]
pub(crate) fn switch_profile(app: tauri::AppHandle, profiles: tauri::State<Profiles>, id: String) -> Result<(), String> {
    if app.try_state::<OutputRoutes>().is_some_and(|routes| routes.any_shown()) {
        return Err("Hide the outputs first: PALTO never switches profile during a service.".into());
    }
    let mut registry = Registry::load(&profiles.base, now_ms());
    if registry.find(&id).as_deref() != Some(id.as_str()) { return Err("That profile no longer exists.".into()); }
    if id == profiles.current { return Ok(()); }
    registry.active = id.clone();
    registry.save(&profiles.base)?;
    log::info!("Switching to profile {id}");
    std::env::set_var(SWITCHED_ENV, "1");
    crate::shutdown_native(&app);
    app.restart()
}
