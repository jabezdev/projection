use super::*;

impl OutputGeometry {
    pub fn validate(&self) -> Result<(), String> {
        if self.width < 64 || self.height < 64 {
            return Err("Custom output geometry must be at least 64 by 64 pixels".into());
        }
        if self.width > 16_384 || self.height > 16_384 {
            return Err("Custom output geometry cannot exceed 16384 pixels".into());
        }
        Ok(())
    }
}

impl OutputMask {
    pub fn validate(&self) -> Result<(), String> {
        let values = [("feather", self.feather), ("top", self.top), ("right", self.right), ("bottom", self.bottom), ("left", self.left)];
        for (name, value) in values {
            if !value.is_finite() {
                return Err(format!("Mask {name} must be a number"));
            }
        }
        if !(0.0..=0.5).contains(&self.feather) {
            return Err("Mask feather must be between 0 and 0.5".into());
        }
        if [self.top, self.right, self.bottom, self.left].iter().any(|edge| !(0.0..=0.45).contains(edge)) {
            return Err("Mask edge crops must be between 0 and 0.45".into());
        }
        if self.top + self.bottom >= 0.9 || self.left + self.right >= 0.9 {
            return Err("Opposing mask edge crops cannot hide the entire screen".into());
        }
        Ok(())
    }
}

impl OutputWall {
    pub fn validate(&self) -> Result<(), String> {
        if !(1..=8).contains(&self.columns) || !(1..=8).contains(&self.rows) {
            return Err("Video wall columns and rows must be between 1 and 8".into());
        }
        if self.column >= self.columns || self.row >= self.rows {
            return Err("Video wall tile position must be within the wall grid".into());
        }
        if !self.overlap.is_finite() || !(0.0..=0.4).contains(&self.overlap) {
            return Err("Video wall edge blend overlap must be between 0 and 0.4".into());
        }
        if !self.gamma.is_finite() || !(1.0..=3.5).contains(&self.gamma) {
            return Err("Video wall blend gamma must be between 1.0 and 3.5".into());
        }
        Ok(())
    }
}

impl OutputDef {
    pub fn validate(&self) -> Result<(), String> {
        if self.id.trim().is_empty() {
            return Err("Output id cannot be empty".into());
        }
        if self.name.trim().is_empty() {
            return Err("Give the output a name".into());
        }
        if self.max_lines > 12 {
            return Err("Max lines per slide must be between 0 and 12".into());
        }
        if !self.inset.is_finite() || !(0.0..=30.0).contains(&self.inset) {
            return Err("Safe inset must be between 0 and 30 percent".into());
        }
        self.mask.validate()?;
        if self.is_permanent() && self.feed.is_some() {
            return Err(format!("{} needs a window. Add a separate feed instead.", self.name));
        }
        if let Some(feed) = &self.feed {
            feed.validate()?;
        }
        if let Some(share) = &self.share {
            share.validate()?;
        }
        if let Some(text_file) = &self.text_file {
            text_file.validate()?;
        }
        if let Some(wall) = &self.wall {
            wall.validate()?;
        }
        Ok(())
    }
}

impl OutputsConfig {
    pub fn validate(&self) -> Result<(), String> {
        if self.outputs.is_empty() || self.outputs.len() > MAX_OUTPUTS {
            return Err(format!("PALTO supports between 1 and {MAX_OUTPUTS} outputs"));
        }
        let mut ids = std::collections::HashSet::new();
        for output in &self.outputs {
            output.validate()?;
            if !ids.insert(output.id.as_str()) {
                return Err(format!("Duplicate output id {}", output.id));
            }
        }
        if self.get(MAIN_AUDIENCE).is_none_or(|o| o.kind != OutputKind::Audience) {
            return Err("The main Projection output must remain an audience output".into());
        }
        if self.get(MAIN_STAGE).is_none_or(|o| o.kind != OutputKind::Stage) {
            return Err("The main Confidence output must remain a stage output".into());
        }
        Ok(())
    }
}
