use crisol_core::ModuleManifest;
use crisol_core::typed::Many2one;
use crisol_loader::ModuleChanges;
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use crate::models::{Company, Group, WindowAction};
use crate::services::{GeneralSettings, NewUserGroups, SettingsValues};

#[model(
    name = "res.config.settings",
    description = "Config Settings",
    company = "company_id",
    transient
)]
pub struct ConfigSettings {
    pub id: i64,
    #[field(string = "Company", required, default = company())]
    pub company_id: Many2one<Company>,
    #[field(string = "Number of Companies", readonly)]
    pub company_count: i64,
    #[field(string = "Number of Active Users", readonly)]
    pub active_user_count: i64,
    #[field(string = "Number of Languages", readonly)]
    pub language_count: i64,
    #[field(string = "Company Name", related = "company_id.name", readonly)]
    pub company_name: Option<String>,
    #[field(string = "Company Informations", text, readonly)]
    pub company_informations: Option<String>,
    #[field(string = "SMS")]
    pub module_sms: bool,
}

#[methods]
impl ConfigSettings {
    pub const RELOAD: &'static str = "reload";

    #[api(read)]
    async fn default_get(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        let mut values = SettingsValues::current(environment).await?;
        if let Json::Object(other) = records.call(environment, "get_values", json!({})).await? {
            values.extend(other);
        }
        Ok(Json::Object(values))
    }

    #[api(private)]
    async fn get_values(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (records, arguments);
        Ok(Json::Object(GeneralSettings::values(environment).await?))
    }

    #[api(read)]
    async fn open_company(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (records, arguments);
        Ok(json!({
            "type": WindowAction::NAME,
            "name": "My Company",
            "view_mode": "form",
            "res_model": Company::NAME,
            "res_id": environment.context().company_id(),
            "target": "current",
        }))
    }

    #[api(read)]
    async fn open_new_user_default_groups(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (records, arguments);
        let group_id = environment.reference(&NewUserGroups::DEFAULT_GROUP).await?;
        Ok(json!({
            "type": WindowAction::NAME,
            "name": "Edit new user default group",
            "view_mode": "form",
            "res_model": Group::NAME,
            "res_id": group_id,
            "target": "new",
        }))
    }

    #[api(private)]
    async fn set_values(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        let names: Vec<String> = SettingsValues::fields(environment)?
            .into_iter()
            .map(|field| field.name)
            .collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        for record in records.read(environment, &names).await? {
            SettingsValues::apply(environment, &record).await?;
        }
        Ok(Json::Null)
    }

    #[api(write)]
    async fn execute(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        records.call(environment, "set_values", json!({})).await?;
        let names: Vec<String> = SettingsValues::fields(environment)?
            .into_iter()
            .map(|field| field.name)
            .collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        for record in records.read(environment, &names).await? {
            let (install, uninstall) =
                SettingsValues::module_switches(environment, &record).await?;
            ModuleChanges::mark(environment, &install, &uninstall).await?;
        }
        Ok(json!({ "type": "ir.actions.client", "tag": Self::RELOAD }))
    }

    #[api(read)]
    async fn module_changes(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let names = |key: &str| -> Vec<String> {
            arguments
                .get(key)
                .and_then(Json::as_array)
                .map(|names| {
                    names
                        .iter()
                        .filter_map(Json::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default()
        };
        let (to_install, to_uninstall) =
            ModuleChanges::plan(environment, &names("install"), &names("uninstall"))?;
        let describe = |manifests: Vec<ModuleManifest>| -> Json {
            manifests
                .into_iter()
                .map(|manifest| json!({ "name": manifest.name, "summary": manifest.summary }))
                .collect()
        };
        Ok(json!({ "install": describe(to_install), "uninstall": describe(to_uninstall) }))
    }
}
