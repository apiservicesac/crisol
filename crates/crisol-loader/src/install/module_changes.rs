use std::collections::BTreeSet;

use crisol_core::{CrisolError, Domain, FieldValues, ModuleGraph, ModuleManifest};
use crisol_orm::{Environment, ModuleState, OrmError, SearchOptions};
use serde_json::json;

use crate::InstalledModule;

pub struct ModuleChanges;

impl ModuleChanges {
    pub fn plan(
        environment: &Environment,
        install: &[String],
        uninstall: &[String],
    ) -> Result<(Vec<ModuleManifest>, Vec<ModuleManifest>), CrisolError> {
        let registry = environment.registry();
        let available = registry.available_modules();
        let installed: BTreeSet<&str> =
            registry.module_order().iter().map(String::as_str).collect();
        let graph = ModuleGraph::new(available.iter().cloned());
        let known: Vec<String> = install
            .iter()
            .filter(|name| available.iter().any(|manifest| &manifest.name == *name))
            .cloned()
            .collect();
        let wanted = graph.closure(&known)?;
        let removed: BTreeSet<&str> = uninstall
            .iter()
            .map(String::as_str)
            .filter(|name| installed.contains(name))
            .collect();
        let mut to_uninstall = Vec::new();
        for name in &installed {
            if graph
                .closure(&[(*name).to_owned()])?
                .iter()
                .any(|dependency| removed.contains(dependency.as_str()))
            {
                to_uninstall.extend(
                    available
                        .iter()
                        .find(|manifest| manifest.name == *name)
                        .cloned(),
                );
            }
        }
        let to_install = available
            .iter()
            .filter(|manifest| {
                wanted.contains(&manifest.name) && !installed.contains(manifest.name.as_str())
            })
            .cloned()
            .collect();
        Ok((to_install, to_uninstall))
    }

    pub async fn mark(
        environment: &mut Environment,
        install: &[String],
        uninstall: &[String],
    ) -> Result<(), OrmError> {
        let (to_install, to_uninstall) = Self::plan(environment, install, uninstall)?;

        environment
            .as_superuser(async |environment| {
                Self::mark_all(environment, &to_install, &to_uninstall).await
            })
            .await?;
        environment.mark_modules();
        Ok(())
    }

    pub async fn mark_upgrade(environment: &mut Environment, ids: &[i64]) -> Result<(), OrmError> {
        let installed = Domain::is_in("id", json!(ids))
            .and(Domain::equal("state", json!(ModuleState::Installed)));
        environment
            .as_superuser(async |environment| {
                environment
                    .search(InstalledModule::NAME, &installed, &SearchOptions::new())
                    .await?
                    .write(
                        environment,
                        FieldValues::new().with("state", ModuleState::ToUpgrade),
                    )
                    .await
            })
            .await?;
        environment.mark_modules();
        Ok(())
    }

    async fn mark_all(
        environment: &mut Environment,
        to_install: &[ModuleManifest],
        to_uninstall: &[ModuleManifest],
    ) -> Result<(), OrmError> {
        for manifest in to_install {
            Self::set_state(environment, manifest, ModuleState::ToInstall).await?;
        }
        for manifest in to_uninstall {
            Self::set_state(environment, manifest, ModuleState::ToRemove).await?;
        }
        Ok(())
    }

    async fn set_state(
        environment: &mut Environment,
        manifest: &ModuleManifest,
        state: ModuleState,
    ) -> Result<(), OrmError> {
        let domain = Domain::equal("name", json!(manifest.name));
        let existing = environment
            .search(InstalledModule::NAME, &domain, &SearchOptions::new())
            .await?;
        if existing.is_empty() {
            let values = FieldValues::new()
                .with("name", manifest.name.as_str())
                .with("summary", manifest.summary.as_str())
                .with("state", state);
            environment
                .create(InstalledModule::NAME, vec![values])
                .await?;
            return Ok(());
        }
        existing
            .write(environment, FieldValues::new().with("state", state))
            .await
    }
}
