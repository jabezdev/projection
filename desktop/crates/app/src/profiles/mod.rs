mod commands;
mod registry;

pub(crate) use commands::*;

use std::path::PathBuf;

use crate::startup::StartupNotice;
use registry::{dir_for, profile_arg, Registry, DEFAULT_ID};

pub(crate) const SWITCHED_ENV: &str = "PALTO_PROFILE_SWITCHED";

pub(crate) struct Profiles {
    pub(crate) base: PathBuf,
    pub(crate) current: String,
}

pub(crate) struct Chosen {
    pub(crate) dir: PathBuf,
    pub(crate) name: String,
    pub(crate) profiles: Profiles,
    pub(crate) notice: Option<StartupNotice>,
}

pub(crate) fn choose(base: PathBuf, now_ms: i64) -> Chosen {
    let registry = Registry::load(&base, now_ms);
    let requested = if std::env::var_os(SWITCHED_ENV).is_some() { None } else { profile_arg(std::env::args()) };
    let (id, notice) = match requested {
        Some(wanted) => match registry.find(&wanted) {
            Some(id) => (id, None),
            None => {
                let fallback = registry.name_of(&registry.active);
                let notice = StartupNotice::new(
                    format!("There is no profile called {wanted}"),
                    format!("PALTO was started with --profile={wanted}, but no profile has that name, so it opened {fallback}."),
                    "Check the name, or create the profile in Settings, Profiles.",
                );
                (registry.active.clone(), Some(notice))
            }
        },
        None => (registry.active.clone(), None),
    };
    let name = registry.name_of(&id);
    Chosen { dir: dir_for(&base, &id), name, profiles: Profiles { base, current: id }, notice }
}

impl Profiles {
    pub(crate) fn is_default(&self) -> bool {
        self.current == DEFAULT_ID
    }
}
