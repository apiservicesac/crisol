use crisol_core::typed::Many2one;
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::{Value as JsonValue, json};

use super::{Company, Group};
use crate::services::{
    GeneralSettings, ModuleChanges, NewUserGroups, SettingsValues, XmlReferences,
};

/// `res.config.settings`: the settings screen, a transient record whose
/// fields say where their value lives (Odoo's conventions, see
/// `SettingKind`): `default_get` reads them, `execute` saves them through
/// `set_values` and asks the server to install or uninstall the modules of
/// `module_*` fields. Modules add fields with `#[extend]` and their own
/// values through `get_values` and `set_values` overrides.
#[model(
    name = "res.config.settings",
    description = "Config Settings",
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
    /// What the web client does after saving: reload everything (Odoo's
    /// `reload` client action), since menus, views and modules may change.
    pub const RELOAD: &'static str = "reload";

    /// The current value of every setting, to create the settings record from.
    #[api(read)]
    async fn default_get(
        environment: &mut Environment,
        records: RecordSet,
        arguments: JsonValue,
    ) -> Result<JsonValue, OrmError> {
        let _ = arguments;
        let mut values = SettingsValues::current(environment).await?;
        if let JsonValue::Object(other) = records.call(environment, "get_values", json!({})).await?
        {
            values.extend(other);
        }
        Ok(JsonValue::Object(values))
    }

    /// Values of the fields no convention covers: General Settings' counts
    /// and company card here; modules override it for theirs.
    #[api(private)]
    async fn get_values(
        environment: &mut Environment,
        records: RecordSet,
        arguments: JsonValue,
    ) -> Result<JsonValue, OrmError> {
        let _ = (records, arguments);
        Ok(JsonValue::Object(
            GeneralSettings::values(environment).await?,
        ))
    }

    /// Update Info: the current company in its form.
    #[api(read)]
    async fn open_company(
        environment: &mut Environment,
        records: RecordSet,
        arguments: JsonValue,
    ) -> Result<JsonValue, OrmError> {
        let _ = (records, arguments);
        Ok(json!({
            "type": "ir.actions.act_window",
            "name": "My Company",
            "view_mode": "form",
            "res_model": Company::NAME,
            "res_id": environment.company_id(),
            "target": "current",
        }))
    }

    /// Default Access Rights: the group whose implied groups every new user
    /// gets (`base.default_user_group`), in its form.
    #[api(read)]
    async fn open_new_user_default_groups(
        environment: &mut Environment,
        records: RecordSet,
        arguments: JsonValue,
    ) -> Result<JsonValue, OrmError> {
        let _ = (records, arguments);
        let group_id = XmlReferences::record_id(environment, NewUserGroups::DEFAULT_GROUP).await?;
        Ok(json!({
            "type": "ir.actions.act_window",
            "name": "Edit new user default group",
            "view_mode": "form",
            "res_model": Group::NAME,
            "res_id": group_id,
            "target": "new",
        }))
    }

    /// Saves defaults, groups and parameters; modules override it for their
    /// own fields.
    #[api(private)]
    async fn set_values(
        environment: &mut Environment,
        records: RecordSet,
        arguments: JsonValue,
    ) -> Result<JsonValue, OrmError> {
        let _ = arguments;
        let names: Vec<String> = SettingsValues::fields(environment)?
            .into_iter()
            .map(|field| field.name)
            .collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        for record in records.read(environment, &names).await? {
            SettingsValues::apply(environment, &record).await?;
        }
        Ok(JsonValue::Null)
    }

    /// Save: `set_values`, then the modules to install and uninstall are
    /// marked for the server. Answers Odoo's `reload` client action.
    #[api(write)]
    async fn execute(
        environment: &mut Environment,
        records: RecordSet,
        arguments: JsonValue,
    ) -> Result<JsonValue, OrmError> {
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

    /// The modules saving would install and uninstall, dependencies and
    /// dependents included, for the confirmation the client shows:
    /// `{"install": ["sale"], "uninstall": []}` → `{"install": [{"name", "summary"}], ..}`.
    #[api(read)]
    async fn module_changes(
        environment: &mut Environment,
        records: RecordSet,
        arguments: JsonValue,
    ) -> Result<JsonValue, OrmError> {
        let _ = records;
        let names = |key: &str| -> Vec<String> {
            arguments
                .get(key)
                .and_then(JsonValue::as_array)
                .map(|names| {
                    names
                        .iter()
                        .filter_map(JsonValue::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default()
        };
        Ok(ModuleChanges::plan_json(
            environment,
            &names("install"),
            &names("uninstall"),
        )?)
    }
}
