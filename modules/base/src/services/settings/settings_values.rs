use crisol_core::{Domain, DomainOperator, FieldKind, FieldValues, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::{Map, Value as Json, json};

use crate::models::{ConfigSettings, InstalledModule};
use crate::services::{
    ConfigParameters, DefaultValues, GroupImplication, SettingKind, SettingsField, XmlReferences,
};

/// Reads and saves `res.config.settings` the way Odoo's `default_get` and
/// `set_values` do, by the kind of each field (`SettingKind`). Values are
/// API JSON (a many2one is its id).
pub struct SettingsValues;

impl SettingsValues {
    /// States of `ir.module.module` that count as installed.
    pub const INSTALLED_STATES: [&'static str; 3] = ["installed", "to install", "to upgrade"];

    pub fn fields(environment: &Environment) -> Result<Vec<SettingsField>, OrmError> {
        let registry = environment.registry().clone();
        Ok(SettingsField::classify(
            registry.model(ConfigSettings::NAME)?,
        )?)
    }

    /// The current value of every default, group, module and parameter
    /// setting; secret parameters (gateway keys) are never read back.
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
                SettingKind::ConfigParameter { .. } if field.definition.secret => None,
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

    /// Saves the defaults, groups and parameters of a settings record whose
    /// value differs from the current one; groups switched off go first. A
    /// secret parameter left blank keeps its value.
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
            let kept_secret = field.definition.secret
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
                    let implied_id = XmlReferences::record_id(environment, implied_group).await?;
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

    /// The modules the record switches on and off: `(install, uninstall)`.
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
        groups: &[String],
        implied_group: &str,
    ) -> Result<bool, OrmError> {
        let implied_id = XmlReferences::record_id(environment, implied_group).await?;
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
        xml_ids: &[String],
    ) -> Result<Vec<i64>, OrmError> {
        let mut ids = Vec::with_capacity(xml_ids.len());
        for xml_id in xml_ids {
            ids.push(XmlReferences::record_id(environment, xml_id).await?);
        }
        Ok(ids)
    }

    async fn module_installed(
        environment: &mut Environment,
        module: &str,
    ) -> Result<bool, OrmError> {
        let domain = Domain::condition("name", DomainOperator::Equal, json!(module)).and(
            Domain::condition("state", DomainOperator::In, json!(Self::INSTALLED_STATES)),
        );
        let count = environment
            .as_superuser(async |environment| {
                environment
                    .search_count(InstalledModule::NAME, &domain)
                    .await
            })
            .await;
        Ok(count? > 0)
    }

    /// A parameter converted to the field's type; the field's default when unset.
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
                .default
                .as_ref()
                .map_or(Json::Bool(false), Value::to_json)
        }))
    }

    /// The id when the record still exists (a parameter may name a deleted one).
    async fn existing(
        environment: &mut Environment,
        model: &str,
        id: i64,
    ) -> Result<Option<i64>, OrmError> {
        let domain = Domain::condition("id", DomainOperator::Equal, json!(id));
        let count = environment
            .as_superuser(async |environment| {
                environment
                    .search_count_with(model, &domain, &SearchOptions::new().include_archived())
                    .await
            })
            .await;
        Ok((count? > 0).then_some(id))
    }

    /// Stores a parameter as Odoo does: blank texts and zero numbers unset it.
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
