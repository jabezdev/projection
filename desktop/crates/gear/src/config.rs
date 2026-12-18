use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::dmx::DmxSettings;
use crate::look::Look;
use crate::presenters::PresentersSettings;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ObsSettings {
    pub enabled: bool,
    pub host: String,
    pub port: u16,
    pub password: String,
}

impl Default for ObsSettings {
    fn default() -> Self {
        Self { enabled: false, host: "127.0.0.1".into(), port: 4455, password: String::new() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectorSettings {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub password: String,
}

impl Default for ProjectorSettings {
    fn default() -> Self {
        Self { name: String::new(), host: String::new(), port: 4352, password: String::new() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectorsSettings {
    pub enabled: bool,
    pub list: Vec<ProjectorSettings>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AtemSettings {
    pub enabled: bool,
    pub host: String,
    pub keyer: u8,
}

impl Default for AtemSettings {
    fn default() -> Self {
        Self { enabled: false, host: String::new(), keyer: 1 }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LookActions {
    pub obs_scene: String,
    pub atem_input: u16,
    pub atem_key: Option<bool>,
    pub dmx_scene: String,
    pub projector_blank: Option<bool>,
}

impl LookActions {
    pub fn is_empty(&self) -> bool {
        *self == LookActions::default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GearConfig {
    pub obs: ObsSettings,
    pub projectors: ProjectorsSettings,
    pub atem: AtemSettings,
    pub dmx: DmxSettings,
    pub presenters: PresentersSettings,
    pub looks: BTreeMap<Look, LookActions>,
}

impl GearConfig {
    pub fn anything_on(&self) -> bool {
        self.obs.enabled || self.projectors.enabled || self.atem.enabled || self.dmx.enabled || self.presenters.enabled
    }

    pub fn validate(&self) -> Result<(), String> {
        let host_ok = |host: &str| !host.trim().is_empty() && !host.contains(char::is_whitespace);
        if self.obs.enabled && !host_ok(&self.obs.host) {
            return Err("Enter the address of the computer running OBS (127.0.0.1 if it is this one).".into());
        }
        if self.projectors.enabled && self.projectors.list.iter().any(|p| !host_ok(&p.host)) {
            return Err("Every projector needs an address, for example 192.168.1.60.".into());
        }
        if self.atem.enabled && !host_ok(&self.atem.host) {
            return Err("Enter the address of the ATEM switcher, for example 192.168.10.240.".into());
        }
        if !(1..=4).contains(&self.atem.keyer) {
            return Err("The ATEM keyer is a number from 1 to 4.".into());
        }
        let mut names = self.dmx.scenes.iter().map(|scene| scene.name.trim());
        if names.any(str::is_empty) {
            return Err("Give every lighting scene a name.".into());
        }
        let mut sorted: Vec<_> = self.dmx.scenes.iter().map(|scene| scene.name.as_str()).collect();
        sorted.sort_unstable();
        if sorted.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err("Two lighting scenes have the same name.".into());
        }
        if self.dmx.universe > 32767 {
            return Err("The universe is a number from 0 to 32767.".into());
        }
        if self.dmx.scenes.iter().flat_map(|scene| &scene.levels).any(|level| level.channel == 0 || level.channel > 512) {
            return Err("Lighting channels are numbered 1 to 512.".into());
        }
        if self.presenters.enabled && self.presenters.targets.iter().any(|t| t.enabled && !host_ok(&t.host)) {
            return Err("Every other presenter needs an address, for example 192.168.1.70.".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dmx::{Level, Scene};

    #[test]
    fn everything_is_off_by_default_and_an_empty_file_loads() {
        let config: GearConfig = serde_json::from_str("{}").unwrap();
        assert!(!config.anything_on());
        assert_eq!(config, GearConfig::default());
        config.validate().unwrap();
        assert_eq!(config.obs.port, 4455);
    }

    #[test]
    fn looks_use_readable_keys_and_survive_a_round_trip() {
        let mut config = GearConfig::default();
        config.looks.insert(Look::Black, LookActions { projector_blank: Some(true), ..LookActions::default() });
        let text = serde_json::to_string(&config).unwrap();
        assert!(text.contains(r#""black":{"#));
        assert_eq!(serde_json::from_str::<GearConfig>(&text).unwrap(), config);
    }

    #[test]
    fn mistakes_are_explained_before_they_are_saved() {
        let mut config = GearConfig::default();
        config.atem.enabled = true;
        assert!(config.validate().unwrap_err().contains("ATEM"));
        config.atem.host = "192.168.10.240".into();
        config.validate().unwrap();
        config.dmx.scenes = vec![Scene { name: "A".into(), levels: vec![Level { channel: 600, value: 1 }], fade_ms: 0 }];
        assert!(config.validate().unwrap_err().contains("1 to 512"));
        config.dmx.scenes = vec![Scene { name: "A".into(), ..Scene::default() }, Scene { name: "A".into(), ..Scene::default() }];
        assert!(config.validate().unwrap_err().contains("same name"));
    }
}
