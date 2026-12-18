use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::versification::Versification;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CatalogueEntry {
    pub id: String,
    pub name: String,
    pub abbreviation: String,
    pub language: String,
    pub language_name: String,
    pub license: String,
    pub copyright: String,
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(default)]
    pub versification: Versification,
    #[serde(default)]
    pub size_kb: u32,
}

pub fn catalogue() -> &'static [CatalogueEntry] {
    static CATALOGUE: OnceLock<Vec<CatalogueEntry>> = OnceLock::new();
    CATALOGUE.get_or_init(|| {
        serde_json::from_str(include_str!("../../../fixtures/bible-catalogue.json")).expect("valid bible-catalogue.json")
    })
}

pub fn catalogue_entry(id: &str) -> Option<&'static CatalogueEntry> {
    catalogue().iter().find(|e| e.id == id)
}
