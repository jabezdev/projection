use std::sync::OnceLock;

use serde::Serialize;

use crate::settings::ConfigStore;

pub const ENV: &str = "PALTO_DISPLAY_SYSTEM";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplaySystem {
    X11,
    Wayland,
}

impl DisplaySystem {
    pub fn name(self) -> &'static str {
        match self {
            Self::X11 => "x11",
            Self::Wayland => "wayland",
        }
    }
}

static CURRENT: OnceLock<DisplaySystem> = OnceLock::new();

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn choose(forced: &str, saved: &str, wayland_session: bool) -> DisplaySystem {
    let wanted = match forced.trim() {
        "" => saved.trim(),
        forced => forced,
    };
    if wanted.eq_ignore_ascii_case("wayland") && wayland_session {
        DisplaySystem::Wayland
    } else {
        DisplaySystem::X11
    }
}

pub fn current() -> DisplaySystem {
    CURRENT.get().copied().unwrap_or(DisplaySystem::X11)
}

#[cfg(target_os = "linux")]
pub fn available() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some_and(|display| !display.is_empty())
}

#[cfg(not(target_os = "linux"))]
pub fn available() -> bool {
    false
}

#[cfg(target_os = "linux")]
pub fn prepare() {
    let forced = std::env::var(ENV).unwrap_or_default();
    let system = choose(&forced, &saved_choice(), available());
    if system == DisplaySystem::X11 {
        log::info!("Native outputs run under XWayland or X11");
    } else {
        log::warn!("Native outputs run on Wayland (experimental): live monitors fall back to still previews");
    }
    std::env::set_var("GDK_BACKEND", system.name());
    let _ = CURRENT.set(system);
}

#[cfg(target_os = "linux")]
fn saved_choice() -> String {
    let Some(base) = dirs::data_dir() else { return String::new() };
    let dir = crate::settings::data_dir(base.join("com.magi.projection"));
    crate::settings::load_config(&dir.join(crate::settings::CONFIG_FILENAME)).linux_display
}

#[derive(Serialize)]
pub struct DisplaySystemInfo {
    available: bool,
    current: &'static str,
    choice: String,
    forced: bool,
}

#[tauri::command]
pub fn get_display_system(config: tauri::State<ConfigStore>) -> DisplaySystemInfo {
    DisplaySystemInfo {
        available: available(),
        current: current().name(),
        choice: config.get().linux_display,
        forced: std::env::var(ENV).is_ok_and(|forced| !forced.trim().is_empty()),
    }
}

#[tauri::command]
pub fn set_display_system(config: tauri::State<ConfigStore>, choice: String) -> Result<(), String> {
    if !matches!(choice.as_str(), "" | "wayland") {
        return Err(format!("Unknown display system {choice}"));
    }
    config.update(|c| c.linux_display = choice).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x11_is_the_default() {
        assert_eq!(choose("", "", true), DisplaySystem::X11);
        assert_eq!(choose("", "x11", true), DisplaySystem::X11);
    }

    #[test]
    fn the_saved_choice_needs_a_wayland_session() {
        assert_eq!(choose("", "wayland", true), DisplaySystem::Wayland);
        assert_eq!(choose("", "wayland", false), DisplaySystem::X11);
    }

    #[test]
    fn the_environment_wins_over_the_saved_choice() {
        assert_eq!(choose("x11", "wayland", true), DisplaySystem::X11);
        assert_eq!(choose("Wayland", "", true), DisplaySystem::Wayland);
        assert_eq!(choose(" wayland ", "", false), DisplaySystem::X11);
    }

    #[test]
    fn unknown_values_fall_back_to_x11() {
        assert_eq!(choose("", "gibberish", true), DisplaySystem::X11);
    }
}
