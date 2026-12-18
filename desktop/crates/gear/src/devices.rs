use crate::atem::{AtemCommand, AtemLink, PORT as ATEM_PORT};
use crate::config::GearConfig;
use crate::dmx::{DmxCommand, DmxLink};
use crate::link::LinkState;
use crate::look::Look;
use crate::obs::{ObsCommand, ObsLink};
use crate::pjlink::{ProjectorCommand, ProjectorLink, Target as ProjectorTarget};
use crate::presenters::{PresenterCommand, PresenterLink};
use crate::status::{GearStatus, Named};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum GearAction {
    ObsStartStream,
    ObsStopStream,
    ObsStartRecording,
    ObsStopRecording,
    ObsScene(String),
    ProjectorsPower(bool),
    ProjectorsBlank(bool),
    AtemCut,
    AtemAuto,
    AtemProgram(u16),
    LightsOff,
    LightsScene(String),
    ProbePresenters,
}

#[derive(Default)]
struct Ready {
    obs: bool,
    projectors: Vec<bool>,
    atem: bool,
    dmx: bool,
}

#[derive(Default)]
pub struct Devices {
    config: GearConfig,
    obs: Option<ObsLink>,
    projectors: Vec<ProjectorLink>,
    atem: Option<AtemLink>,
    dmx: Option<DmxLink>,
    presenters: Vec<(usize, PresenterLink)>,
    ready: Ready,
}

impl Devices {
    pub fn config(&self) -> &GearConfig {
        &self.config
    }

    pub fn configure(&mut self, new: GearConfig) {
        if new.obs != self.config.obs {
            self.obs = new.obs.enabled.then(|| ObsLink::spawn(&new.obs.host, new.obs.port, &new.obs.password));
            self.ready.obs = false;
        }
        if new.projectors != self.config.projectors {
            self.projectors = match new.projectors.enabled {
                true => new.projectors.list.iter().map(|p| ProjectorLink::spawn(ProjectorTarget { host: p.host.clone(), port: p.port, password: p.password.clone() })).collect(),
                false => Vec::new(),
            };
            self.ready.projectors = vec![false; self.projectors.len()];
        }
        if new.atem != self.config.atem {
            self.atem = new.atem.enabled.then(|| AtemLink::spawn(&new.atem.host, ATEM_PORT));
            self.ready.atem = false;
        }
        if new.dmx != self.config.dmx {
            self.dmx = new.dmx.enabled.then(|| DmxLink::spawn(new.dmx.clone()));
            self.ready.dmx = false;
        }
        if new.presenters != self.config.presenters {
            self.presenters = match new.presenters.enabled {
                true => new.presenters.targets.iter().enumerate().filter(|(_, t)| t.enabled).map(|(i, t)| (i, PresenterLink::spawn(t.clone()))).collect(),
                false => Vec::new(),
            };
        }
        self.config = new;
    }

    pub fn apply_obs(&self, look: Look) {
        let scene = self.config.looks.get(&look).map(|a| a.obs_scene.as_str()).unwrap_or_default();
        if let (Some(link), false) = (&self.obs, scene.is_empty()) {
            link.send(ObsCommand::Scene(scene.to_string()));
        }
    }

    pub fn apply_projectors(&self, look: Look) {
        let Some(blank) = self.config.looks.get(&look).and_then(|a| a.projector_blank) else { return };
        self.projectors.iter().for_each(|link| link.send(ProjectorCommand::Blank(blank)));
    }

    pub fn apply_atem(&self, look: Look) {
        let (Some(link), Some(actions)) = (&self.atem, self.config.looks.get(&look)) else { return };
        if actions.atem_input != 0 {
            link.send(AtemCommand::Program(actions.atem_input));
        }
        if let Some(on) = actions.atem_key {
            link.send(AtemCommand::Key { keyer: self.config.atem.keyer, on });
        }
    }

    pub fn apply_dmx(&self, look: Look) {
        let scene = self.config.looks.get(&look).map(|a| a.dmx_scene.as_str()).unwrap_or_default();
        if let (Some(link), false) = (&self.dmx, scene.is_empty()) {
            link.send(DmxCommand::Scene(scene.to_string()));
        }
    }

    pub fn apply_look(&self, look: Look) {
        self.apply_obs(look);
        self.apply_projectors(look);
        self.apply_atem(look);
        self.apply_dmx(look);
    }

    pub fn sync(&mut self, look: Look) {
        let connected = |state: LinkState| state == LinkState::Connected;
        let obs = self.obs.as_ref().is_some_and(|l| connected(l.status().health.state));
        if obs && !self.ready.obs {
            self.apply_obs(look);
        }
        self.ready.obs = obs;
        let atem = self.atem.as_ref().is_some_and(|l| connected(l.status().health.state));
        if atem && !self.ready.atem {
            self.apply_atem(look);
        }
        self.ready.atem = atem;
        let dmx = self.dmx.as_ref().is_some_and(|l| connected(l.status().health.state));
        if dmx && !self.ready.dmx {
            self.apply_dmx(look);
        }
        self.ready.dmx = dmx;
        let blank = self.config.looks.get(&look).and_then(|a| a.projector_blank);
        for (index, link) in self.projectors.iter().enumerate() {
            let now = connected(link.status().health.state);
            if now && !self.ready.projectors[index] {
                if let Some(blank) = blank {
                    link.send(ProjectorCommand::Blank(blank));
                }
            }
            self.ready.projectors[index] = now;
        }
    }

    pub fn act(&self, action: GearAction) {
        match action {
            GearAction::ObsStartStream => self.obs_send(ObsCommand::StartStream),
            GearAction::ObsStopStream => self.obs_send(ObsCommand::StopStream),
            GearAction::ObsStartRecording => self.obs_send(ObsCommand::StartRecording),
            GearAction::ObsStopRecording => self.obs_send(ObsCommand::StopRecording),
            GearAction::ObsScene(name) => self.obs_send(ObsCommand::Scene(name)),
            GearAction::ProjectorsPower(on) => self.projectors.iter().for_each(|l| l.send(ProjectorCommand::Power(on))),
            GearAction::ProjectorsBlank(on) => self.projectors.iter().for_each(|l| l.send(ProjectorCommand::Blank(on))),
            GearAction::AtemCut => self.atem_send(AtemCommand::Cut),
            GearAction::AtemAuto => self.atem_send(AtemCommand::Auto),
            GearAction::AtemProgram(source) => self.atem_send(AtemCommand::Program(source)),
            GearAction::LightsOff => self.dmx.iter().for_each(|l| l.send(DmxCommand::Blackout)),
            GearAction::LightsScene(name) => self.dmx.iter().for_each(|l| l.send(DmxCommand::Scene(name.clone()))),
            GearAction::ProbePresenters => self.presenters.iter().for_each(|(_, l)| l.send(PresenterCommand::Probe)),
        }
    }

    pub fn present(&self, command: PresenterCommand) {
        self.presenters.iter().for_each(|(_, link)| link.send(command));
    }

    pub fn text_file(&self) -> &str {
        &self.config.presenters.text_file
    }

    fn obs_send(&self, command: ObsCommand) {
        self.obs.iter().for_each(|l| l.send(command.clone()));
    }

    fn atem_send(&self, command: AtemCommand) {
        self.atem.iter().for_each(|l| l.send(command));
    }

    pub fn status(&self) -> GearStatus {
        let listed = &self.config.projectors.list;
        let targets = &self.config.presenters.targets;
        GearStatus {
            obs: self.obs.as_ref().map(ObsLink::status),
            projectors: self.projectors.iter().zip(listed).map(|(link, p)| Named { name: p.name.clone(), host: p.host.clone(), status: link.status() }).collect(),
            atem: self.atem.as_ref().map(AtemLink::status),
            dmx: self.dmx.as_ref().map(DmxLink::status),
            presenters: self.presenters.iter().map(|(i, link)| Named { name: targets[*i].name.clone(), host: targets[*i].host.clone(), status: link.status() }).collect(),
            text_file_problem: None,
        }
    }
}
