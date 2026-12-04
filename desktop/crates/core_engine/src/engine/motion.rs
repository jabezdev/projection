use std::collections::BTreeMap;

use ::motion::Region;
use protocol::{DisplayMode, SessionItemKind};

use super::*;

impl Engine {
    fn active_theme(&self) -> Option<String> {
        let program = &self.state.program_state;
        let item = program.active_item_id.as_deref().and_then(|id| self.state.service.as_ref()?.item(id))?;
        item.theme_id.clone().filter(|id| self.state.themes.iter().any(|t| &t.id == id))
    }

    fn derive_fields(&self) -> BTreeMap<String, String> {
        let program = &self.state.program_state;
        let mut fields = BTreeMap::new();
        fields.insert("line".to_string(), program.active_text.clone());
        let item = program.active_item_id.as_deref().and_then(|id| self.state.service.as_ref()?.item(id));
        let Some(item) = item else { return fields };
        if let Some(title) = item.title.clone().filter(|t| !t.is_empty()) {
            fields.insert("name".into(), title.clone());
            fields.insert("title".into(), title.clone());
            if matches!(item.kind, SessionItemKind::Text { .. }) && item.song.is_none() {
                fields.insert("ref".into(), title);
                fields.insert("verse".into(), program.active_text.clone());
            }
        }
        if let Some(song) = item.song.as_ref().filter(|s| !s.title.is_empty()) {
            fields.insert("title".into(), song.title.clone());
        }
        fields
    }

    fn change_region(&self) -> Region {
        let id = self.state.program_state.motion.theme_id.as_deref();
        let template = self.state.themes.iter().find(|t| Some(t.id.as_str()) == id).and_then(|t| t.motion.as_ref());
        if template.is_some_and(|t| t.duration_update > 0.0) { Region::Update } else { Region::In }
    }

    fn set_region(&mut self, region: Region, now_ms: i64) {
        let motion = &mut self.state.program_state.motion;
        motion.region = region;
        motion.region_started_ms = now_ms;
    }

    pub(super) fn sync_motion(&mut self, now_ms: i64) {
        let live = self.state.program_state.display == DisplayMode::Live;
        let theme = self.active_theme().filter(|_| live);
        let current = self.state.program_state.motion.clone();
        let Some(theme) = theme else {
            if current.theme_id.is_some() && current.region != Region::Out {
                self.set_region(Region::Out, now_ms);
            }
            return;
        };
        let fields = self.derive_fields();
        if current.theme_id.as_ref() != Some(&theme) || current.region == Region::Out {
            let motion = &mut self.state.program_state.motion;
            motion.theme_id = Some(theme);
            motion.fields = fields;
            self.set_region(Region::In, now_ms);
        } else if current.fields != fields {
            self.state.program_state.motion.fields = fields;
            self.set_region(self.change_region(), now_ms);
        }
    }

    pub(super) fn motion_play(&mut self, now_ms: i64) {
        let Some(theme) = self.active_theme() else { return };
        let fields = self.derive_fields();
        let motion = &mut self.state.program_state.motion;
        motion.theme_id = Some(theme);
        motion.fields = fields;
        self.set_region(Region::In, now_ms);
    }

    pub(super) fn motion_next(&mut self, now_ms: i64) {
        if self.state.program_state.motion.theme_id.is_none() {
            return;
        }
        let fields = self.derive_fields();
        self.state.program_state.motion.fields.extend(fields);
        self.set_region(self.change_region(), now_ms);
    }

    pub(super) fn motion_out(&mut self, now_ms: i64) {
        if self.state.program_state.motion.theme_id.is_some() {
            self.set_region(Region::Out, now_ms);
        }
    }

    pub(super) fn motion_update(&mut self, fields: BTreeMap<String, String>, now_ms: i64) {
        if self.state.program_state.motion.theme_id.is_none() {
            return;
        }
        self.state.program_state.motion.fields.extend(fields);
        self.set_region(self.change_region(), now_ms);
    }
}
