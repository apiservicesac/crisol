use std::sync::Arc;

use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_loader::{InstallReport, ModuleInstaller, OrphanCleaner};
use crisol_orm::{Environment, Module, RegistryBuilder, SearchOptions};
use serde_json::json;

use crate::{ApiError, ServerState};

/// Installs, upgrades and uninstalls the modules a request marked (`to
/// install`, `to upgrade`, `to remove` in `ir.module.module`, as settings
/// and Odoo's buttons do),
/// once that request committed: the data of removed modules is deleted,
/// then a registry with the new set of modules installs and updates them
/// all in one transaction and replaces the server's registry. Tables and
/// columns of removed modules stay, as Crisol never drops them.
pub struct ModuleOperations;

impl ModuleOperations {
    pub const MODULE_MODEL: &'static str = "ir.module.module";
    pub const TO_INSTALL: &'static str = "to install";
    pub const TO_REMOVE: &'static str = "to remove";
    pub const TO_UPGRADE: &'static str = "to upgrade";
    pub const UNINSTALLED: &'static str = "uninstalled";

    pub async fn apply_pending(state: &ServerState) -> Result<(), ApiError> {
        let current = state.registry.current();
        let mut environment =
            Environment::begin_with(current.clone(), &state.pool, &state.environment_services())
                .await?;
        let pending = environment
            .search_read(
                Self::MODULE_MODEL,
                &Domain::condition(
                    "state",
                    DomainOperator::In,
                    json!([Self::TO_INSTALL, Self::TO_REMOVE, Self::TO_UPGRADE]),
                ),
                &["name", "state"],
                &SearchOptions::new(),
            )
            .await?;
        if pending.is_empty() {
            environment.rollback().await?;
            return Ok(());
        }
        let names_in = |wanted: &str| -> Vec<String> {
            pending
                .iter()
                .filter(|row| row.get("state").and_then(Value::as_text) == Some(wanted))
                .filter_map(|row| row.get("name").and_then(Value::as_text).map(str::to_owned))
                .collect()
        };
        let (to_install, to_remove) = (names_in(Self::TO_INSTALL), names_in(Self::TO_REMOVE));
        let mut report = InstallReport::default();
        OrphanCleaner::remove_module_data(&mut environment, &to_remove, &mut report).await?;
        let removed = Domain::condition("name", DomainOperator::In, json!(to_remove));
        environment
            .search(Self::MODULE_MODEL, &removed, &SearchOptions::new())
            .await?
            .write(
                &mut environment,
                FieldValues::new().with("state", Self::UNINSTALLED),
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
