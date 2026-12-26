use std::path::PathBuf;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct BuildManifest {
    pub name: String,
    pub group: String,
    pub version: String,
}

impl BuildManifest {
    pub fn get_full_name(&self) -> String {
        format!("{}.{}", self.group, self.name)
    }
}