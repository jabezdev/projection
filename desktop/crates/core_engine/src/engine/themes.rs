use protocol::model::Theme;

use super::*;

impl Engine {
    pub(super) fn save_theme(&mut self, theme: Theme) {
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
