use crisol_loader::PendingModules;
use crisol_orm::Module;

use crate::{ApiError, ServerState};

pub(crate) struct ModuleOperations;

impl ModuleOperations {
    pub(crate) async fn apply_pending(state: &ServerState) -> Result<(), ApiError> {
        let mut environment = state.begin_environment().await?;
        let modules: Vec<&dyn Module> =
            state.modules.iter().map(|module| module.as_ref()).collect();
        let Some(applied) = PendingModules::apply(&mut environment, &modules).await? else {
            environment.rollback().await?;
            return Ok(());
        };
        environment.commit().await?;
        tracing::info!(
            modules = applied.installed.join(", "),
            removed = applied.removed.join(", "),
            "modules installed and uninstalled"
        );
        state.registry.replace(applied.registry);
        Ok(())
    }
}
