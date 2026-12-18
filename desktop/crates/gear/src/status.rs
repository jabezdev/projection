use serde::Serialize;

use crate::atem::AtemStatus;
use crate::dmx::DmxStatus;
use crate::obs::ObsStatus;
use crate::pjlink::ProjectorStatus;
use crate::presenters::PresenterStatus;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Named<T> {
    pub name: String,
    pub host: String,
    pub status: T,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct GearStatus {
    pub obs: Option<ObsStatus>,
    pub projectors: Vec<Named<ProjectorStatus>>,
    pub atem: Option<AtemStatus>,
    pub dmx: Option<DmxStatus>,
    pub presenters: Vec<Named<PresenterStatus>>,
    pub text_file_problem: Option<String>,
}
