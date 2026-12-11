use std::collections::{BTreeMap, BTreeSet};

use super::ModuleManifest;
use crate::CrisolError;

pub struct ModuleGraph {
    manifests: BTreeMap<String, ModuleManifest>,
}

impl ModuleGraph {
    pub fn new(manifests: impl IntoIterator<Item = ModuleManifest>) -> Self {
        Self {
            manifests: manifests
                .into_iter()
                .map(|manifest| (manifest.name.clone(), manifest))
                .collect(),
        }
    }

    pub fn closure(&self, requested: &[String]) -> Result<BTreeSet<String>, CrisolError> {
        let mut selected = BTreeSet::new();
        for name in requested {
            self.add_with_dependencies(name, &mut selected)?;
        }
        loop {
            let newcomers: Vec<String> = self
                .manifests
                .values()
                .filter(|manifest| manifest.auto_install && !selected.contains(&manifest.name))
                .filter(|manifest| {
                    manifest
                        .depends
                        .iter()
                        .all(|depend| selected.contains(depend))
                })
                .map(|manifest| manifest.name.clone())
                .collect();
            if newcomers.is_empty() {
                return Ok(selected);
            }
            for name in newcomers {
                self.add_with_dependencies(&name, &mut selected)?;
            }
        }
    }

    pub fn load_order(&self, modules: &BTreeSet<String>) -> Result<Vec<String>, CrisolError> {
        let mut ordered = Vec::with_capacity(modules.len());
        let mut placed = BTreeSet::new();
        while ordered.len() < modules.len() {
            let ready = modules
                .iter()
                .filter(|name| !placed.contains(*name))
                .find(|name| {
                    self.manifests[*name]
                        .depends
                        .iter()
                        .all(|depend| placed.contains(depend))
                })
                .cloned();
            match ready {
                Some(name) => {
                    placed.insert(name.clone());
                    ordered.push(name);
                }
                None => {
                    let pending: Vec<&String> = modules
                        .iter()
                        .filter(|name| !placed.contains(*name))
                        .collect();
                    return Err(CrisolError::ModuleDependency(format!(
                        "dependency cycle between {pending:?}"
                    )));
                }
            }
        }
        Ok(ordered)
    }

    fn add_with_dependencies(
        &self,
        name: &str,
        selected: &mut BTreeSet<String>,
    ) -> Result<(), CrisolError> {
        if selected.contains(name) {
            return Ok(());
        }
        let manifest = self.manifests.get(name).ok_or_else(|| {
            CrisolError::ModuleDependency(format!("module `{name}` is not available"))
        })?;
        selected.insert(name.to_owned());
        for depend in &manifest.depends {
            self.add_with_dependencies(depend, selected)?;
        }
        Ok(())
    }
}
