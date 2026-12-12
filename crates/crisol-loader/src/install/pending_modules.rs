use std::sync::Arc;

use crisol_core::{Domain, FieldValues, Value};
use crisol_orm::{Environment, Module, ModuleState, RegistryBuilder, SearchOptions};
use serde_json::json;

use crate::{
    AppliedModules, InstallReport, InstalledModule, LoaderError, ModuleInstaller, OrphanCleaner,
};

pub struct PendingModules;

impl PendingModules {
    pub async fn apply(
        environment: &mut Environment,
        available: &[&dyn Module],
    ) -> Result<Option<AppliedModules>, LoaderError> {
        let pending = environment
            .search_read(
                InstalledModule::NAME,
                &Domain::is_in(
                    "state",
                    json!([
                        ModuleState::ToInstall,
                        ModuleState::ToRemove,
                        ModuleState::ToUpgrade
                    ]),
                ),
                &["name", "state"],
                &SearchOptions::new(),
            )
            .await?;
        if pending.is_empty() {
            return Ok(None);
        }
        let to_install = Self::names_in(&pending, ModuleState::ToInstall);
        let removed = Self::names_in(&pending, ModuleState::ToRemove);
        Self::uninstall(environment, &removed).await?;
        let mut requested: Vec<String> = environment
            .registry()
            .module_order()
            .iter()
            .filter(|name| !removed.contains(name))
            .cloned()
            .collect();
        requested.extend(to_install);
        let registry = Arc::new(RegistryBuilder::build(available, &requested)?);
        environment.set_registry(registry.clone());
        let report = ModuleInstaller::install(environment, available).await?;
        Ok(Some(AppliedModules {
            registry,
            installed: report.modules,
            removed,
        }))
    }

    async fn uninstall(environment: &mut Environment, names: &[String]) -> Result<(), LoaderError> {
        let mut report = InstallReport::default();
        OrphanCleaner::remove_module_data(environment, names, &mut report).await?;
        environment
            .search(
                InstalledModule::NAME,
                &Domain::is_in("name", json!(names)),
                &SearchOptions::new(),
            )
            .await?
            .write(
                environment,
                FieldValues::new().with("state", ModuleState::Uninstalled),
            )
            .await?;
        Ok(())
    }

    fn names_in(pending: &[FieldValues], wanted: ModuleState) -> Vec<String> {
        pending
            .iter()
            .filter(|row| row.get("state").and_then(Value::as_text) == Some(wanted.code()))
            .filter_map(|row| row.get("name").and_then(Value::as_text).map(str::to_owned))
            .collect()
    }
}
