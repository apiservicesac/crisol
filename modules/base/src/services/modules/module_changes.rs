use std::collections::BTreeSet;

use crisol_core::{
    CrisolError, Domain, DomainOperator, FieldValues, ModuleGraph, ModuleManifest, Value,
};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::{Value as Json, json};

use crate::models::InstalledModule;

/// Which modules switching `module_*` settings installs and uninstalls, and
/// the marks that ask the server to do it (Odoo's `to install` and
/// `to remove` states). Installing a module brings the modules it depends
/// on; uninstalling one takes the installed modules that depend on it.
pub struct ModuleChanges;

impl ModuleChanges {
    pub const TO_INSTALL: &'static str = "to install";
    pub const TO_REMOVE: &'static str = "to remove";
    pub const UNINSTALLED: &'static str = "uninstalled";

    /// `(to install, to uninstall)` with their dependencies and dependents.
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

    /// The plan as the client shows it: names and summaries.
    pub fn plan_json(
        environment: &Environment,
        install: &[String],
        uninstall: &[String],
    ) -> Result<Json, CrisolError> {
        let (to_install, to_uninstall) = Self::plan(environment, install, uninstall)?;
        let describe = |manifests: Vec<ModuleManifest>| -> Json {
            manifests
                .into_iter()
                .map(|manifest| json!({ "name": manifest.name, "summary": manifest.summary }))
                .collect()
        };
        Ok(json!({ "install": describe(to_install), "uninstall": describe(to_uninstall) }))
    }

    /// Marks the modules of the plan in `ir.module.module`; the server
    /// installs and uninstalls them once the transaction commits.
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
            .await
    }

    async fn mark_all(
        environment: &mut Environment,
        to_install: &[ModuleManifest],
        to_uninstall: &[ModuleManifest],
    ) -> Result<(), OrmError> {
        for manifest in to_install {
            Self::set_state(environment, manifest, Self::TO_INSTALL).await?;
        }
        for manifest in to_uninstall {
            Self::set_state(environment, manifest, Self::TO_REMOVE).await?;
        }
        Ok(())
    }

    async fn set_state(
        environment: &mut Environment,
        manifest: &ModuleManifest,
        state: &str,
    ) -> Result<(), OrmError> {
        let domain = Domain::condition("name", DomainOperator::Equal, json!(manifest.name));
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
            .write(
                environment,
                FieldValues::new().with("state", Value::from(state)),
            )
            .await
    }
}
