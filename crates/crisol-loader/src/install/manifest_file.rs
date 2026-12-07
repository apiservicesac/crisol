use crisol_core::ModuleManifest;
use serde::Deserialize;

use crate::LoaderError;

/// The `manifest.toml` of a module.
#[derive(Debug, Clone, Deserialize)]
pub struct ManifestFile {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub depends: Vec<String>,
    #[serde(default)]
    pub auto_install: bool,
    /// Name shown in the Apps screen.
    #[serde(default)]
    pub shortdesc: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub website: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub license: Option<String>,
    #[serde(default)]
    pub application: bool,
    /// Lucide icon name.
    #[serde(default)]
    pub icon: String,
    /// Data files, relative to the module folder, in load order.
    #[serde(default)]
    pub data: Vec<String>,
}

impl ManifestFile {
    pub const FILE_NAME: &'static str = "manifest.toml";

    pub fn parse(path: &str, content: &str) -> Result<Self, LoaderError> {
        toml::from_str(content).map_err(|error| LoaderError::Manifest {
            path: path.to_owned(),
            reason: error.to_string(),
        })
    }

    pub fn manifest(&self) -> ModuleManifest {
        let depends: Vec<&str> = self.depends.iter().map(String::as_str).collect();
        let mut manifest = ModuleManifest::new(&self.name, &self.version, &self.summary)
            .depends(&depends)
            .shortdesc(&self.shortdesc)
            .description(&self.description)
            .author(&self.author)
            .website(&self.website)
            .category(&self.category)
            .icon(&self.icon);
        if let Some(license) = &self.license {
            manifest = manifest.license(license);
        }
        if self.auto_install {
            manifest = manifest.auto_install();
        }
        if self.application {
            manifest = manifest.application();
        }
        manifest
    }
}
