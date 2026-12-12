use std::sync::Arc;

use crisol_core::{Domain, FieldValues, Value};
use crisol_loader::{InstallReport, ModuleInstaller, OrphanCleaner};
use crisol_orm::{Module, ModuleState, RegistryBuilder, SearchOptions};
use serde_json::json;

use crate::{ApiError, ServerState};

pub(crate) struct ModuleOperations;

impl ModuleOperations {
    pub(crate) const MODULE_MODEL: &'static str = "ir.module.module";

    pub(crate) async fn apply_pending(state: &ServerState) -> Result<(), ApiError> {
        let mut environment = state.begin_environment().await?;
        let current = environment.registry().clone();
        let pending = environment
            .search_read(
                Self::MODULE_MODEL,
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
            environment.rollback().await?;
            return Ok(());
        }
        let names_in = |wanted: ModuleState| -> Vec<String> {
            pending
                .iter()
                .filter(|row| row.get("state").and_then(Value::as_text) == Some(wanted.code()))
                .filter_map(|row| row.get("name").and_then(Value::as_text).map(str::to_owned))
                .collect()
        };
        let (to_install, to_remove) = (
            names_in(ModuleState::ToInstall),
            names_in(ModuleState::ToRemove),
        );
        let mut report = InstallReport::default();
        OrphanCleaner::remove_module_data(&mut environment, &to_remove, &mut report).await?;
        let removed = Domain::is_in("name", json!(to_remove));
        environment
            .search(Self::MODULE_MODEL, &removed, &SearchOptions::new())
            .await?
            .write(
                &mut environment,
                FieldValues::new().with("state", ModuleState::Uninstalled),
            )
            .await?;
        let mut requested: Vec<String> = current
            .module_order()
            .iter()
            .filter(|name| !to_remove.contains(name))
            .cloned()
            .collect();
        requested.extend(to_install);
        let modules: Vec<&dyn Module> =
            state.modules.iter().map(|module| module.as_ref()).collect();
        let registry = Arc::new(RegistryBuilder::build(&modules, &requested)?);
        environment.set_registry(registry.clone());
        let installed = ModuleInstaller::install(&mut environment, &modules).await?;
        environment.commit().await?;
        tracing::info!(
            modules = installed.modules.join(", "),
            removed = to_remove.join(", "),
            "modules installed and uninstalled"
        );
        state.registry.replace(registry);
        Ok(())
    }
}
