use crisol_core::{Domain, ExternalIdentifier, FieldKind, FieldValues, Value};
use crisol_loader::InstalledModule;
use crisol_orm::{Environment, ModuleState, OrmError, SearchOptions};
use serde_json::{Map, Value as Json, json};

use crate::models::ConfigSettings;
use crate::services::{
    ConfigParameters, DefaultValues, GroupImplication, SettingKind, SettingsField,
};

pub struct SettingsValues;

impl SettingsValues {
    pub const INSTALLED_STATES: [ModuleState; 3] = [
        ModuleState::Installed,
        ModuleState::ToInstall,
        ModuleState::ToUpgrade,
    ];

    pub fn fields(environment: &Environment) -> Result<Vec<SettingsField>, OrmError> {
        let registry = environment.registry().clone();
        Ok(SettingsField::classify(
            registry.model(ConfigSettings::NAME)?,
        )?)
    }

    pub async fn current(environment: &mut Environment) -> Result<Map<String, Json>, OrmError> {
        let mut values = Map::new();
        for field in Self::fields(environment)? {
            let value = match &field.kind {
                SettingKind::Default {
                    model,
                    field: target,
                } => DefaultValues::get(environment, model, target, None, None).await?,
                SettingKind::Group {
                    groups,
                    implied_group,
                } => {
                    let on = Self::implies(environment, groups, implied_group).await?;
                    Some(field.switch_json(on))
                }
                SettingKind::Module { module } => {
                    let installed = Self::module_installed(environment, module).await?;
                    Some(field.switch_json(installed))
                }
                SettingKind::ConfigParameter { .. }
                    if field.definition.confidentiality.is_secret() =>
                {
                    None
                }
                SettingKind::ConfigParameter { key } => {
                    Some(Self::parameter(environment, &field, key).await?)
                }
                SettingKind::Other => None,
            };
            if let Some(value) = value {
                values.insert(field.name.clone(), value);
            }
        }
        Ok(values)
    }

    // A secret parameter left blank keeps its value.
    pub async fn apply(
        environment: &mut Environment,
        record: &FieldValues,
    ) -> Result<(), OrmError> {
        let current = Self::current(environment).await?;
        let mut fields = Self::fields(environment)?;
        fields.sort_by_key(|field| {
            matches!(field.kind, SettingKind::Group { .. })
                && field.is_on(record.get(&field.name).unwrap_or(&Value::Null))
        });
        for field in fields {
            let value = record.get(&field.name).cloned().unwrap_or(Value::Null);
            let json = Self::json(&field, &value);
            let kept_secret = field.definition.confidentiality.is_secret()
                && value.as_text().is_none_or(|text| text.trim().is_empty());
            if current.get(&field.name) == Some(&json) || kept_secret {
                continue;
            }
            match &field.kind {
                SettingKind::Default {
                    model,
                    field: target,
                } => {
                    DefaultValues::set(environment, model, target, &json, None, None).await?;
                }
                SettingKind::Group {
                    groups,
                    implied_group,
                } => {
                    let group_ids = Self::resolve(environment, groups).await?;
                    let implied_id = environment.reference(implied_group).await?;
                    if field.is_on(&value) {
                        GroupImplication::apply(environment, &group_ids, implied_id).await?;
                    } else {
                        GroupImplication::remove(environment, &group_ids, implied_id).await?;
                    }
                }
                SettingKind::ConfigParameter { key } => {
                    Self::save_parameter(environment, &field, key, &value).await?
                }
                SettingKind::Module { .. } | SettingKind::Other => {}
            }
        }
        Ok(())
    }

    pub async fn module_switches(
        environment: &mut Environment,
        record: &FieldValues,
    ) -> Result<(Vec<String>, Vec<String>), OrmError> {
        let mut install = Vec::new();
        let mut uninstall = Vec::new();
        for field in Self::fields(environment)? {
            let SettingKind::Module { module } = &field.kind else {
                continue;
            };
            let wanted = field.is_on(record.get(&field.name).unwrap_or(&Value::Null));
            let installed = environment
                .registry()
                .module_order()
                .iter()
                .any(|name| name == module);
            if wanted && !installed {
                install.push(module.clone());
            } else if !wanted && installed {
                uninstall.push(module.clone());
            }
        }
        Ok((install, uninstall))
    }

    fn json(field: &SettingsField, value: &Value) -> Json {
        match field.kind {
            SettingKind::Group { .. } | SettingKind::Module { .. } => {
                field.switch_json(field.is_on(value))
            }
            _ => value.to_json(),
        }
    }

    async fn implies(
        environment: &mut Environment,
        groups: &[ExternalIdentifier],
        implied_group: &ExternalIdentifier,
    ) -> Result<bool, OrmError> {
        let implied_id = environment.reference(implied_group).await?;
        for group_id in Self::resolve(environment, groups).await? {
            if !GroupImplication::all_implied(environment, &[group_id])
                .await?
                .contains(&implied_id)
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    async fn resolve(
        environment: &mut Environment,
        groups: &[ExternalIdentifier],
    ) -> Result<Vec<i64>, OrmError> {
        let mut ids = Vec::with_capacity(groups.len());
        for group in groups {
            ids.push(environment.reference(group).await?);
        }
        Ok(ids)
    }

    async fn module_installed(
        environment: &mut Environment,
        module: &str,
    ) -> Result<bool, OrmError> {
        let domain = Domain::equal("name", json!(module))
            .and(Domain::is_in("state", json!(Self::INSTALLED_STATES)));
        let count = environment
            .as_superuser(async |environment| {
                environment
                    .search_count(InstalledModule::NAME, &domain, &SearchOptions::new())
                    .await
            })
            .await;
        Ok(count? > 0)
    }

    async fn parameter(
        environment: &mut Environment,
        field: &SettingsField,
        key: &str,
    ) -> Result<Json, OrmError> {
        let stored = match &field.definition.kind {
            FieldKind::Boolean => ConfigParameters::get_bool(environment, key)
                .await?
                .map(Json::from),
            FieldKind::Integer => ConfigParameters::get_int(environment, key)
                .await?
                .map(Json::from),
            FieldKind::Float => ConfigParameters::get_float(environment, key)
                .await?
                .map(Json::from),
            FieldKind::Many2one { comodel, .. } => {
                match ConfigParameters::get_int(environment, key).await? {
                    Some(id) => Self::existing(environment, comodel, id)
                        .await?
                        .map(Json::from),
                    None => None,
                }
            }
            _ => ConfigParameters::get_str(environment, key)
                .await?
                .map(Json::from),
        };
        Ok(stored.unwrap_or_else(|| {
            field
                .definition
                .default_value()
                .map_or(Json::Bool(false), Value::to_json)
        }))
    }

    async fn existing(
        environment: &mut Environment,
        model: &str,
        id: i64,
    ) -> Result<Option<i64>, OrmError> {
        let domain = Domain::equal("id", json!(id));
        let count = environment
            .as_superuser(async |environment| {
                environment
                    .search_count(model, &domain, &SearchOptions::new().include_archived())
                    .await
            })
            .await;
        Ok((count? > 0).then_some(id))
    }

    async fn save_parameter(
        environment: &mut Environment,
        field: &SettingsField,
        key: &str,
        value: &Value,
    ) -> Result<(), OrmError> {
        match (&field.definition.kind, value) {
            (FieldKind::Boolean, _) => {
                ConfigParameters::set_bool(environment, key, Some(value == &Value::Boolean(true)))
                    .await
            }
            (FieldKind::Integer | FieldKind::Many2one { .. }, Value::Integer(number))
                if *number != 0 =>
            {
                ConfigParameters::set_int(environment, key, Some(*number)).await
            }
            (FieldKind::Float, Value::Float(number)) if *number != 0.0 => {
                ConfigParameters::set_float(environment, key, Some(*number)).await
            }
            (_, Value::Text(text)) if !text.trim().is_empty() => {
                ConfigParameters::set_str(environment, key, Some(text.trim())).await
            }
            (_, Value::DateTime(moment)) => {
                ConfigParameters::set_str(environment, key, Some(&moment.to_rfc3339())).await
            }
            _ => ConfigParameters::set_str(environment, key, None).await,
        }
    }
}
