use motion::MotionTemplate;

use super::Layout;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Theme {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motion: Option<MotionTemplate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<Layout>,
}

impl Theme {
    pub fn from_layout(id: &str, name: &str, layout: Layout) -> Theme {
        let motion = super::compile_layout(&crate::OutputConfig::default(), &layout, id, name);
        Theme { id: id.into(), name: name.into(), motion: Some(motion), layout: Some(layout) }
    }
}
