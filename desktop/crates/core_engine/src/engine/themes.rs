use protocol::model::Theme;
use protocol::{EngineEvent, LiveService};

use super::*;

impl Engine {
    pub(super) fn save_theme(&mut self, theme: Theme) {
        match self.state.themes.iter_mut().find(|t| t.id == theme.id) {
            Some(existing) => *existing = theme,
            None => self.state.themes.push(theme),
        }
    }

    pub(super) fn delete_theme(&mut self, theme_id: &str, ports: &mut Ports, errors: &mut Vec<EngineEvent>) -> bool {
        self.state.themes.retain(|t| t.id != theme_id);
        let Some(live) = &self.state.service else { return false };
        let mut service = live.service.clone();
        let mut touched = false;
        for item in service.items.iter_mut().filter(|i| i.theme_id.as_deref() == Some(theme_id)) {
            item.theme_id = None;
            touched = true;
        }
        if !touched {
            self.sync_motion(ports.now_ms);
            return false;
        }
        self.persist(service, ports, errors)
    }

    pub(super) fn set_item_theme(&mut self, item_id: &str, theme_id: Option<String>, ports: &mut Ports, errors: &mut Vec<EngineEvent>) -> bool {
        let theme_id = theme_id.filter(|id| self.state.themes.iter().any(|t| &t.id == id));
        let Some(live) = &self.state.service else { return false };
        let mut service = live.service.clone();
        let Some(item) = service.items.iter_mut().find(|i| i.id == item_id) else { return false };
        if item.theme_id == theme_id {
            return false;
        }
        item.theme_id = theme_id;
        self.persist(service, ports, errors)
    }

    fn persist(&mut self, service: protocol::model::Service, ports: &mut Ports, errors: &mut Vec<EngineEvent>) -> bool {
        let id = service.id.clone();
        let saved: anyhow::Result<LiveService> = ports.store.save_service(&service);
        self.replace_service(saved, &id, ports, errors)
    }
}
