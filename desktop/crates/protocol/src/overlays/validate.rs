use std::collections::HashSet;

use super::*;

impl MessageTemplate {
    pub fn validate(&self) -> Result<(), String> {
        if self.id.trim().is_empty() {
            return Err("Message template id cannot be empty".into());
        }
        if self.name.trim().is_empty() {
            return Err("Give the message template a name".into());
        }
        if self.template.trim().is_empty() {
            return Err("Message template text cannot be empty".into());
        }
        if self.ticker_speed < 40 || self.ticker_speed > 400 {
            return Err("Ticker speed must be between 40 and 400".into());
        }
        if self.duration_secs > 3600 {
            return Err("Message duration cannot exceed 3600 seconds".into());
        }
        if self.ticker_passes > 50 {
            return Err("Ticker pass count cannot exceed 50".into());
        }
        Ok(())
    }
}

impl PropStyle {
    pub fn validate(&self) -> Result<(), String> {
        if !self.background_opacity.is_finite() || !(0.0..=100.0).contains(&self.background_opacity) {
            return Err("Prop background opacity must be between 0 and 100".into());
        }
        if !self.font_size_pct.is_finite() || !(1.0..=12.0).contains(&self.font_size_pct) {
            return Err("Prop text size must be between 1 and 12 percent".into());
        }
        Ok(())
    }
}

impl PropDef {
    pub fn validate(&self) -> Result<(), String> {
        if self.id.trim().is_empty() {
            return Err("Prop id cannot be empty".into());
        }
        if self.name.trim().is_empty() {
            return Err("Give the prop a name".into());
        }
        if !self.margin_x.is_finite() || !(0.0..=40.0).contains(&self.margin_x) || !self.margin_y.is_finite() || !(0.0..=40.0).contains(&self.margin_y) {
            return Err("Prop margins must be between 0 and 40 percent".into());
        }
        self.style.validate()?;
        if let Some(secs) = self.auto_clear_secs {
            if secs == 0 || secs > 3600 {
                return Err("Auto-clear time must be between 1 and 3600 seconds".into());
            }
        }
        match &self.content {
            PropKind::LogoBadge { scale_pct, opacity, .. } | PropKind::Image { scale_pct, opacity, .. } => {
                if !scale_pct.is_finite() || !(4.0..=100.0).contains(scale_pct) {
                    return Err("Overlay image scale must be between 4 and 100 percent".into());
                }
                if !opacity.is_finite() || !(5.0..=100.0).contains(opacity) {
                    return Err("Overlay image opacity must be between 5 and 100 percent".into());
                }
            }
            PropKind::Ticker { speed, .. } => {
                if *speed < 40 || *speed > 400 {
                    return Err("Ticker speed must be between 40 and 400".into());
                }
            }
            PropKind::Clock { .. } | PropKind::Countdown { .. } | PropKind::TextBanner { .. } => {}
        }
        Ok(())
    }
}

impl AnnouncementLoop {
    pub fn validate(&self) -> Result<(), String> {
        if self.id.trim().is_empty() {
            return Err("Announcement loop id cannot be empty".into());
        }
        if self.name.trim().is_empty() {
            return Err("Give the announcement loop a name".into());
        }
        if !(2..=600).contains(&self.interval_secs) {
            return Err("Announcement interval must be between 2 and 600 seconds".into());
        }
        if self.slides.len() > MAX_ANNOUNCEMENT_SLIDES {
            return Err(format!("An announcement loop supports at most {MAX_ANNOUNCEMENT_SLIDES} slides"));
        }
        let mut slide_ids = HashSet::new();
        for slide in &self.slides {
            if slide.id.trim().is_empty() || !slide_ids.insert(slide.id.as_str()) {
                return Err("Every announcement slide needs a unique id".into());
            }
            if let Some(secs) = slide.duration_secs {
                if !(2..=600).contains(&secs) {
                    return Err("Slide duration must be between 2 and 600 seconds".into());
                }
            }
        }
        Ok(())
    }
}

impl LogoSettings {
    pub fn validate(&self) -> Result<(), String> {
        if !self.scale_pct.is_finite() || !(10.0..=100.0).contains(&self.scale_pct) {
            return Err("Logo scale must be between 10 and 100 percent".into());
        }
        if !self.watermark_scale_pct.is_finite() || !(4.0..=40.0).contains(&self.watermark_scale_pct) {
            return Err("Logo watermark scale must be between 4 and 40 percent".into());
        }
        if !self.watermark_opacity.is_finite() || !(5.0..=100.0).contains(&self.watermark_opacity) {
            return Err("Logo watermark opacity must be between 5 and 100 percent".into());
        }
        Ok(())
    }
}

impl OverlaysConfig {
    pub fn validate(&self) -> Result<(), String> {
        if self.templates.len() > MAX_TEMPLATES {
            return Err(format!("PALTO stores at most {MAX_TEMPLATES} message templates"));
        }
        let mut ids = HashSet::new();
        for tpl in &self.templates {
            tpl.validate()?;
            if !ids.insert(tpl.id.as_str()) {
                return Err(format!("Duplicate message template id {}", tpl.id));
            }
        }
        if self.props.len() > MAX_PROPS {
            return Err(format!("PALTO stores at most {MAX_PROPS} persistent props"));
        }
        ids.clear();
        for prop in &self.props {
            prop.validate()?;
            if !ids.insert(prop.id.as_str()) {
                return Err(format!("Duplicate prop id {}", prop.id));
            }
        }
        if self.announcements.len() > MAX_ANNOUNCEMENT_LOOPS {
            return Err(format!("PALTO stores at most {MAX_ANNOUNCEMENT_LOOPS} announcement loops"));
        }
        ids.clear();
        for loop_def in &self.announcements {
            loop_def.validate()?;
            if !ids.insert(loop_def.id.as_str()) {
                return Err(format!("Duplicate announcement loop id {}", loop_def.id));
            }
        }
        self.logo.validate()?;
        Ok(())
    }
}
