use std::path::Path;

use crisol_core::ModuleManifest;
use crisol_orm::{Module, ModuleDataFile, ModuleTranslationFile, RegistryBuilder};
use crisol_views::{DataFileParser, DeclaredModel};

use crate::{CsvDataReader, DeclaredModelConverter, LoaderError, TranslationFileChain};

/// A module made only of files: `manifest.toml` plus XML data files that may
/// declare models and fields (`<model>`), views and records. No compilation.
#[derive(Debug, Clone)]
pub struct DeclarativeModule {
    manifest: ModuleManifest,
    data_files: Vec<ModuleDataFile>,
    declared_models: Vec<DeclaredModel>,
    translation_files: Vec<ModuleTranslationFile>,
}

impl DeclarativeModule {
    pub fn load(directory: &Path) -> Result<Self, LoaderError> {
        let manifest_path = directory.join(ModuleManifest::FILE_NAME);
        let manifest =
            ModuleManifest::from_toml(&Self::read(&manifest_path)?).map_err(|error| {
                LoaderError::Manifest {
                    path: manifest_path.display().to_string(),
                    reason: error.to_string(),
                }
            })?;
        let mut data_files = Vec::with_capacity(manifest.data.len());
        let mut declared_models = Vec::new();
        for relative in &manifest.data {
            let path = directory.join(relative);
            let content = Self::read(&path)?;
            if !CsvDataReader::is_csv(relative) {
                declared_models.extend(DataFileParser::parse(&content)?.models);
            }
            data_files.push(ModuleDataFile::new(relative, &content));
        }
        Ok(Self {
            manifest,
            data_files,
            declared_models,
            translation_files: Self::translations(directory)?,
        })
    }

    /// Every `.po` and `.pot` file of `i18n/` and `i18n_extra/`, sorted by path.
    fn translations(directory: &Path) -> Result<Vec<ModuleTranslationFile>, LoaderError> {
        let mut files = Vec::new();
        for folder in TranslationFileChain::FOLDERS {
            let Ok(entries) = std::fs::read_dir(directory.join(folder)) else {
                continue;
            };
            for path in entries.filter_map(Result::ok).map(|entry| entry.path()) {
                let Some(file_name) = path.file_name().and_then(|name| name.to_str()) else {
                    continue;
                };
                let file = ModuleTranslationFile::new(&format!("{folder}/{file_name}"), "");
                if file.language().is_some() || file.is_template() {
                    files.push(ModuleTranslationFile {
                        content: Self::read(&path)?,
                        ..file
                    });
                }
            }
        }
        files.sort_by(|left, right| left.path.cmp(&right.path));
        Ok(files)
    }

    fn read(path: &Path) -> Result<String, LoaderError> {
        std::fs::read_to_string(path).map_err(|error| LoaderError::File {
            path: path.display().to_string(),
            reason: error.to_string(),
        })
    }
}

impl Module for DeclarativeModule {
    fn manifest(&self) -> ModuleManifest {
        self.manifest.clone()
    }

    /// Declarations were validated by the parser; a conversion error here
    /// (unknown type, missing comodel) is reported by the registry build.
    fn register(&self, registry: &mut RegistryBuilder) {
        for declared in &self.declared_models {
            if declared.is_extension {
                match DeclaredModelConverter::extension(declared) {
                    Ok(extension) => registry.extend(extension),
                    Err(error) => registry.report_error(error),
                }
            } else {
                match DeclaredModelConverter::definition(declared) {
                    Ok(definition) => registry.model(definition),
                    Err(error) => registry.report_error(error),
                }
            }
        }
    }

    fn data_files(&self) -> Vec<ModuleDataFile> {
        self.data_files.clone()
    }

    fn translation_files(&self) -> Vec<ModuleTranslationFile> {
        self.translation_files.clone()
    }
}
