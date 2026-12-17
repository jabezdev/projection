use serde::{Deserialize, Serialize};

use crate::Action;

pub const MAX_STEPS: usize = 50;
pub const MAX_WAIT_MS: u32 = 10 * 60 * 1000;
pub const MAX_MACROS: usize = 100;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "step", rename_all = "snake_case")]
pub enum MacroStep {
    Do { action: Action },
    Wait { ms: u32 },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Macro {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub on_start: bool,
    pub steps: Vec<MacroStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct MacroFile {
    pub macros: Vec<Macro>,
}

impl MacroFile {
    pub fn validate(&self) -> Result<(), String> {
        if self.macros.len() > MAX_MACROS {
            return Err(format!("PALTO keeps up to {MAX_MACROS} macros"));
        }
        for (index, item) in self.macros.iter().enumerate() {
            let name = item.name.trim();
            if name.is_empty() {
                return Err("Give every macro a name".into());
            }
            if self.macros[..index].iter().any(|other| other.id == item.id) {
                return Err("Two macros have the same id".into());
            }
            if item.steps.len() > MAX_STEPS {
                return Err(format!("{name} has more than {MAX_STEPS} steps"));
            }
            for step in &item.steps {
                match step {
                    MacroStep::Do { action } if action.is_macro() => return Err(format!("{name} cannot run other macros")),
                    MacroStep::Wait { ms } if *ms > MAX_WAIT_MS => return Err(format!("{name} waits longer than 10 minutes in one step")),
                    _ => {}
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn macro_of(steps: Vec<MacroStep>) -> MacroFile {
        MacroFile { macros: vec![Macro { id: "1".into(), name: "Opening".into(), on_start: false, steps }] }
    }

    #[test]
    fn a_macro_is_a_list_of_actions_and_waits() {
        let file = macro_of(vec![MacroStep::Do { action: Action::Black { on: Some(true) } }, MacroStep::Wait { ms: 2000 }, MacroStep::Do { action: Action::Logo { on: Some(true) } }]);
        file.validate().unwrap();
        let text = serde_json::to_string(&file).unwrap();
        assert!(text.contains(r#"{"step":"do","action":{"action":"black","on":true}}"#));
        assert_eq!(serde_json::from_str::<MacroFile>(&text).unwrap(), file);
    }

    #[test]
    fn macros_cannot_loop_or_run_away() {
        assert!(macro_of(vec![MacroStep::Do { action: Action::RunMacro { macro_id: "1".into() } }]).validate().is_err());
        assert!(macro_of(vec![MacroStep::Wait { ms: MAX_WAIT_MS + 1 }]).validate().is_err());
        assert!(macro_of(vec![MacroStep::Wait { ms: 1 }; MAX_STEPS + 1]).validate().is_err());
        let mut unnamed = macro_of(Vec::new());
        unnamed.macros[0].name = "  ".into();
        assert!(unnamed.validate().is_err());
    }
}
