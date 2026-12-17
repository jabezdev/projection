use std::path::{Path, PathBuf};
use std::sync::Mutex;

use render_engine::GpuMode;
use serde::{Deserialize, Serialize};

use crate::settings::write_atomic;
use crate::startup::{NoticeAction, StartupNotice};

pub const FILENAME: &str = "graphics-state.json";
pub const AUTOMATIC: &str = "automatic";
pub const STABLE_AFTER: std::time::Duration = std::time::Duration::from_secs(45);

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
struct State {
    rung: String,
    starting: bool,
}

pub struct Ladder {
    path: PathBuf,
    state: Mutex<State>,
    pinned: Option<GpuMode>,
}

pub struct Plan {
    pub first: GpuMode,
    pub notice: Option<StartupNotice>,
}

pub fn label(mode: GpuMode) -> &'static str {
    match mode {
        GpuMode::Automatic => "Automatic (the graphics card's own driver)",
        GpuMode::Compatible => "Compatible (OpenGL)",
        GpuMode::Software => "Software (no graphics card)",
    }
}

impl Ladder {
    pub fn begin(dir: &Path, choice: &str, steps_down: bool) -> (Self, Plan) {
        let path = dir.join(FILENAME);
        let previous: State = std::fs::read(&path).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
        let pinned = GpuMode::parse(choice).filter(|_| choice != AUTOMATIC);
        let saved = GpuMode::parse(&previous.rung).unwrap_or_default();
        let (first, notice) = match pinned {
            Some(mode) => (mode, None),
            None if previous.starting && steps_down => match saved.next() {
                Some(next) => (next, Some(stepped_down(saved, next))),
                None => (saved, None),
            },
            None => (saved, None),
        };
        let ladder = Self { path, state: Mutex::new(State::default()), pinned };
        ladder.write(State { rung: first.name().into(), starting: true });
        (ladder, Plan { first, notice })
    }

    pub fn started_with(&self, wanted: GpuMode, used: GpuMode) -> Option<StartupNotice> {
        if self.pinned.is_none() {
            self.write(State { rung: used.name().into(), starting: true });
        }
        (used != wanted).then(|| fell_back(wanted, used))
    }

    pub fn stable(&self) {
        let Ok(mut state) = self.state.lock() else { return };
        let settled = State { starting: false, ..state.clone() };
        self.save(&settled);
        *state = settled;
    }

    pub fn reset(dir: &Path) {
        let _ = std::fs::remove_file(dir.join(FILENAME));
    }

    pub fn rung(&self) -> GpuMode {
        self.state.lock().ok().and_then(|state| GpuMode::parse(&state.rung)).unwrap_or_default()
    }

    fn write(&self, state: State) {
        self.save(&state);
        if let Ok(mut current) = self.state.lock() {
            *current = state;
        }
    }

    fn save(&self, state: &State) {
        if let Err(e) = write_atomic(&self.path, state) {
            log::warn!("Saving {}: {e}", self.path.display());
        }
    }
}

fn stepped_down(from: GpuMode, to: GpuMode) -> StartupNotice {
    log::warn!("The last start did not settle; stepping graphics down from {} to {}", from.name(), to.name());
    StartupNotice::new(
        "PALTO switched to safer graphics",
        format!("The last start stopped within a minute of opening, so this start uses {} graphics instead of {}.", to.name(), from.name()),
        "Carry on as normal. If the screens look slow, open System settings and use Try automatic graphics again once a technician has updated the graphics driver.",
    ).with(NoticeAction::System)
}

fn fell_back(wanted: GpuMode, used: GpuMode) -> StartupNotice {
    log::warn!("Graphics {} did not start; running with {}", wanted.name(), used.name());
    StartupNotice::new(
        "The screens started with safer graphics",
        format!("The {} graphics could not open the projection screen, so PALTO used {} graphics instead.", wanted.name(), used.name()),
        "Carry on as normal. Update the graphics driver when you can, then use Try automatic graphics again in System settings.",
    ).with(NoticeAction::System)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("magi-gpu-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_first_start_uses_automatic_graphics() {
        let dir = temp_dir();
        let (_, plan) = Ladder::begin(&dir, AUTOMATIC, true);
        assert_eq!(plan.first, GpuMode::Automatic);
        assert!(plan.notice.is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_start_that_never_settled_steps_down_once_per_failure() {
        let dir = temp_dir();
        let (_, first) = Ladder::begin(&dir, AUTOMATIC, true);
        assert_eq!(first.first, GpuMode::Automatic);
        let (_, second) = Ladder::begin(&dir, AUTOMATIC, true);
        assert_eq!(second.first, GpuMode::Compatible);
        assert!(second.notice.is_some());
        let (_, third) = Ladder::begin(&dir, AUTOMATIC, true);
        assert_eq!(third.first, GpuMode::Software);
        let (_, fourth) = Ladder::begin(&dir, AUTOMATIC, true);
        assert_eq!(fourth.first, GpuMode::Software);
        assert!(fourth.notice.is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_settled_start_keeps_its_rung() {
        let dir = temp_dir();
        let (_, _) = Ladder::begin(&dir, AUTOMATIC, true);
        let (ladder, plan) = Ladder::begin(&dir, AUTOMATIC, true);
        assert_eq!(plan.first, GpuMode::Compatible);
        ladder.stable();
        let (_, again) = Ladder::begin(&dir, AUTOMATIC, true);
        assert_eq!(again.first, GpuMode::Compatible);
        assert!(again.notice.is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_start_that_never_settled_does_not_step_down_when_stepping_is_off() {
        let dir = temp_dir();
        let (_, _) = Ladder::begin(&dir, AUTOMATIC, false);
        let (_, plan) = Ladder::begin(&dir, AUTOMATIC, false);
        assert_eq!(plan.first, GpuMode::Automatic);
        assert!(plan.notice.is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_pinned_choice_never_steps_down() {
        let dir = temp_dir();
        let (_, _) = Ladder::begin(&dir, "compatible", true);
        let (_, plan) = Ladder::begin(&dir, "compatible", true);
        assert_eq!(plan.first, GpuMode::Compatible);
        assert!(plan.notice.is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn falling_back_in_the_same_start_is_remembered_and_announced() {
        let dir = temp_dir();
        let (ladder, plan) = Ladder::begin(&dir, AUTOMATIC, true);
        let notice = ladder.started_with(plan.first, GpuMode::Compatible);
        assert!(notice.is_some());
        assert_eq!(ladder.rung(), GpuMode::Compatible);
        assert!(ladder.started_with(GpuMode::Compatible, GpuMode::Compatible).is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn resetting_goes_back_to_automatic() {
        let dir = temp_dir();
        let (ladder, _) = Ladder::begin(&dir, AUTOMATIC, true);
        ladder.started_with(GpuMode::Automatic, GpuMode::Software);
        ladder.stable();
        Ladder::reset(&dir);
        assert_eq!(Ladder::begin(&dir, AUTOMATIC, true).1.first, GpuMode::Automatic);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
