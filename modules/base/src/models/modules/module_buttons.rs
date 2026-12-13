use crisol_core::CodeTerm;
use crisol_loader::{InstalledModule, ModuleChanges};
use crisol_macros::{extend, methods};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use crate::BaseModule;
use crate::models::ModuleUninstall;
use crate::services::ActionResponse;

#[extend(model = InstalledModule::NAME)]
pub struct ModuleButtons {}

#[methods]
impl ModuleButtons {
    pub const BASE: &'static str = "base";
    pub const BASE_UNINSTALL: CodeTerm = CodeTerm::new(
        BaseModule::NAME,
        "The `base` module cannot be uninstalled",
        file!(),
    );
    pub const MESSAGES: [CodeTerm; 1] = [Self::BASE_UNINSTALL];

    #[api(write)]
    async fn button_immediate_install(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        let names = InstalledModule::names(environment, records.ids()).await?;
        ModuleChanges::mark(environment, &names, &[]).await?;
        Ok(Self::reload())
    }

    #[api(write)]
    async fn button_immediate_upgrade(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        ModuleChanges::mark_upgrade(environment, records.ids()).await?;
        Ok(Self::reload())
    }

    #[api(write)]
    async fn button_uninstall_wizard(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        let names = InstalledModule::names(environment, records.ids()).await?;
        if names.iter().any(|name| name == Self::BASE) {
            return Err(environment.user_error(Self::BASE_UNINSTALL));
        }
        ModuleUninstall::open(environment, records.ids()).await
    }
}

impl ModuleButtons {
    fn reload() -> Json {
        ActionResponse::Reload.to_json()
    }
}
