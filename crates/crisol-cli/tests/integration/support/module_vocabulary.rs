use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub(crate) struct ModuleVocabulary {
    namespaces: BTreeSet<String>,
    tables: BTreeSet<String>,
    kernel_models: BTreeSet<String>,
}

impl ModuleVocabulary {
    const FIXTURES_CRATE: &'static str = "crisol-test-fixtures";
    const MODEL_ATTRIBUTE: &'static str = "#[model(";
    const NAME_ARGUMENT: &'static str = "name = \"";
    const RELATION_TABLE_SUFFIX: &'static str = "_rel";

    pub(crate) fn of_workspace(root: &Path) -> Self {
        let mut module_models = BTreeSet::new();
        let mut namespaces = BTreeSet::new();
        for module in Self::crates_in(&root.join("modules")) {
            namespaces.insert(module.file_name().unwrap().to_string_lossy().into_owned());
            module_models.extend(Self::models_of(&module));
        }
        let kernel_models: BTreeSet<String> = Self::crates_in(&root.join("crates"))
            .iter()
            .filter(|kernel_crate| !kernel_crate.ends_with(Self::FIXTURES_CRATE))
            .flat_map(|kernel_crate| Self::models_of(kernel_crate))
            .collect();
        namespaces.extend(
            module_models
                .union(&kernel_models)
                .filter_map(|model| model.split('.').next())
                .map(str::to_owned),
        );
        Self {
            namespaces,
            tables: module_models
                .iter()
                .map(|model| model.replace('.', "_"))
                .collect(),
            kernel_models,
        }
    }

    fn crates_in(folder: &Path) -> Vec<PathBuf> {
        std::fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.is_dir())
            .collect()
    }

    fn models_of(crate_folder: &Path) -> Vec<String> {
        let mut files = Vec::new();
        Self::collect_sources(&crate_folder.join("src"), &mut files);
        files
            .iter()
            .flat_map(|file| Self::declared_models(&std::fs::read_to_string(file).unwrap()))
            .collect()
    }

    pub(crate) fn collect_sources(folder: &Path, files: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(folder) else {
            return;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                Self::collect_sources(&path, files);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                files.push(path);
            }
        }
    }

    pub(crate) fn kernel_models(&self) -> Vec<&str> {
        self.kernel_models.iter().map(String::as_str).collect()
    }

    fn declared_models(source: &str) -> Vec<String> {
        source
            .split(Self::MODEL_ATTRIBUTE)
            .skip(1)
            .filter_map(|attribute| {
                let (_, after_name) = attribute.split_once(Self::NAME_ARGUMENT)?;
                let (name, _) = after_name.split_once('"')?;
                Some(name.to_owned())
            })
            .collect()
    }

    pub(crate) fn module_words(&self, literal: &str) -> Vec<String> {
        literal
            .split(|character: char| {
                !(character.is_ascii_alphanumeric() || "_.".contains(character))
            })
            .map(|word| word.trim_matches('.'))
            .filter(|word| self.belongs_to_a_module(word))
            .map(str::to_owned)
            .collect()
    }

    fn belongs_to_a_module(&self, word: &str) -> bool {
        if word.is_empty() || word.chars().any(|character| character.is_ascii_uppercase()) {
            return false;
        }
        match word.split_once('.') {
            Some((namespace, rest)) => {
                namespace.starts_with(|character: char| character.is_ascii_lowercase())
                    && !rest.is_empty()
                    && rest.split('.').all(|segment| !segment.is_empty())
                    && self.namespaces.contains(namespace)
                    && !self.kernel_models.contains(word)
            }
            None => {
                self.tables.contains(word)
                    || (word.ends_with(Self::RELATION_TABLE_SUFFIX)
                        && self
                            .tables
                            .iter()
                            .any(|table| word.starts_with(&format!("{table}_"))))
            }
        }
    }
}
