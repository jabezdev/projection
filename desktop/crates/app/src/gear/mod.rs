mod commands;

use std::path::PathBuf;
use std::sync::Mutex;

use gear::{Gear, GearAction, GearConfig};
use protocol::InputAction;

pub use commands::*;

pub const FILENAME: &str = "gear.json";

pub struct GearState {
    pub gear: Gear,
    pub config: Mutex<GearConfig>,
    pub path: PathBuf,
}

pub fn action(input: InputAction) -> Option<GearAction> {
    Some(match input {
        InputAction::ObsStartStream => GearAction::ObsStartStream,
        InputAction::ObsStopStream => GearAction::ObsStopStream,
        InputAction::ObsStartRecording => GearAction::ObsStartRecording,
        InputAction::ObsStopRecording => GearAction::ObsStopRecording,
        InputAction::ProjectorsOn => GearAction::ProjectorsPower(true),
        InputAction::ProjectorsOff => GearAction::ProjectorsPower(false),
        InputAction::ProjectorsBlank => GearAction::ProjectorsBlank(true),
        InputAction::ProjectorsUnblank => GearAction::ProjectorsBlank(false),
        InputAction::AtemCut => GearAction::AtemCut,
        InputAction::AtemAuto => GearAction::AtemAuto,
        InputAction::LightsOff => GearAction::LightsOff,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_gear_inputs_reach_the_gear() {
        assert_eq!(action(InputAction::AtemCut), Some(GearAction::AtemCut));
        assert_eq!(action(InputAction::ProjectorsOff), Some(GearAction::ProjectorsPower(false)));
        assert_eq!(action(InputAction::Next), None);
        let gear_actions = InputAction::ALL.iter().filter(|a| action(**a).is_some()).count();
        assert_eq!(gear_actions, 11);
    }
}
