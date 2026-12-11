use serde::Deserialize;

use crate::CrisolError;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleManifest {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub depends: Vec<String>,
    #[serde(default)]
    pub auto_install: bool,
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
    #[serde(default = "ModuleManifest::default_license")]
    pub license: String,
    #[serde(default)]
    pub application: bool,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub data: Vec<String>,
    #[serde(default)]
    pub renamed_identifiers: Vec<String>,
}

impl ModuleManifest {
    pub(crate) const DEFAULT_LICENSE: &'static str = "LGPL-3";
    pub const FILE_NAME: &'static str = "manifest.toml";

    pub fn new(name: &str, version: &str, summary: &str) -> Self {
        Self {
            name: name.to_owned(),
            version: version.to_owned(),
            summary: summary.to_owned(),
            depends: Vec::new(),
            auto_install: false,
            shortdesc: String::new(),
            description: String::new(),
            author: String::new(),
            website: String::new(),
            category: String::new(),
            license: Self::DEFAULT_LICENSE.to_owned(),
            application: false,
            icon: String::new(),
            data: Vec::new(),
            renamed_identifiers: Vec::new(),
        }
    }

    pub fn from_toml(content: &str) -> Result<Self, CrisolError> {
        toml::from_str(content).map_err(|error| CrisolError::Manifest(error.to_string()))
    }

    fn default_license() -> String {
        Self::DEFAULT_LICENSE.to_owned()
    }

    pub fn depends(mut self, modules: &[&str]) -> Self {
        self.depends = modules.iter().map(|name| (*name).to_owned()).collect();
        self
    }

    pub fn auto_install(mut self) -> Self {
        self.auto_install = true;
        self
    }

    pub fn shortdesc(mut self, shortdesc: &str) -> Self {
        self.shortdesc = shortdesc.to_owned();
        self
    }

    pub fn description(mut self, description: &str) -> Self {
        self.description = description.to_owned();
        self
    }

    pub fn author(mut self, author: &str) -> Self {
        self.author = author.to_owned();
        self
    }

    pub fn website(mut self, website: &str) -> Self {
        self.website = website.to_owned();
        self
    }

    pub fn category(mut self, category: &str) -> Self {
        self.category = category.to_owned();
        self
    }

    pub fn license(mut self, license: &str) -> Self {
        self.license = license.to_owned();
        self
    }

    pub fn application(mut self) -> Self {
        self.application = true;
        self
    }

    pub fn icon(mut self, icon: &str) -> Self {
        self.icon = icon.to_owned();
        self
    }
}
