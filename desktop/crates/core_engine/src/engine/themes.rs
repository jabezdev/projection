use protocol::model::Theme;

use super::*;

impl Engine {
    pub(super) fn save_theme(&mut self, mut theme: Theme) {
        if let Some(layout) = &theme.layout {
            theme.motion = Some(protocol::model::compile_layout(&protocol::OutputConfig::default(), layout, &theme.id, &theme.name));
        }
        match self.state.themes.iter_mut().find(|t| t.id == theme.id) {
            Some(existing) => *existing = theme,
            None => self.state.themes.push(theme),
        }
    }

    pub(super) fn delete_theme(&mut self, theme_id: &str) {
        self.state.themes.retain(|t| t.id != theme_id);
        self.forget_theme(theme_id);
    }
}
