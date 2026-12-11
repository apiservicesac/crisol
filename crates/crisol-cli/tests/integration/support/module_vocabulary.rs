use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// What only modules may name: their model names (`res.partner`), the
/// tables of those models (`res_partner`, `res_groups_users_rel`), their
/// external identifiers (`base.group_user`) and anything else under the
/// namespace of a module (`web.base.url`). The models the kernel crates own
/// are left out: they are the kernel's to name.
pub(crate) struct ModuleVocabulary {
    namespaces: BTreeSet<String>,
    tables: BTreeSet<String>,
}

impl ModuleVocabulary {
    /// The models the kernel crates own or will own (`docs/01-architecture.md`,
    /// "What the kernel owns"): naming them in a kernel crate is not a
    /// dependency on a module.
    pub(crate) const KERNEL_OWNED_MODELS: [&'static str; 17] = [
        "auth.session",
        "crisol.field.access",
        "crisol.grant",
        "crisol.job",
        "crisol.permission.state",
        "ir.attachment",
        "ir.cron",
        "ir.cron.trigger",
        "ir.model",
        "ir.model.data",
        "ir.model.fields",
        "ir.model.fields.selection",
        "ir.module.category",
        "ir.module.module",
        "ir.module.module.dependency",
        "ir.ui.view",
        "res.lang",
    ];
    const MODEL_ATTRIBUTE: &'static str = "#[model(";
    const NAME_ARGUMENT: &'static str = "name = \"";
    const RELATION_TABLE_SUFFIX: &'static str = "_rel";

    /// Read from the module folders of the workspace: every module's name
    /// and the models its `#[model(name = "…")]` declare.
    pub(crate) fn of_workspace(root: &Path) -> Self {
        let modules = root.join("modules");
        let mut namespaces = BTreeSet::new();
        let mut models = BTreeSet::new();
        for entry in std::fs::read_dir(&modules).unwrap() {
            let module = entry.unwrap().path();
            if !module.is_dir() {
                continue;
            }
            namespaces.insert(module.file_name().unwrap().to_string_lossy().into_owned());
            let mut files = Vec::new();
            Self::collect_sources(&module.join("src"), &mut files);
            for file in files {
                models.extend(Self::declared_models(
                    &std::fs::read_to_string(file).unwrap(),
                ));
            }
        }
        let module_models: Vec<&String> = models
            .iter()
            .filter(|model| !Self::KERNEL_OWNED_MODELS.contains(&model.as_str()))
            .collect();
        namespaces.extend(
            models
                .iter()
                .filter_map(|model| model.split('.').next())
                .map(str::to_owned),
        );
        let tables = module_models
            .iter()
            .map(|model| model.replace('.', "_"))
            .collect();
        Self { namespaces, tables }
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

    /// The words of a string literal that belong to a module.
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
                    && !Self::KERNEL_OWNED_MODELS.contains(&word)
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
