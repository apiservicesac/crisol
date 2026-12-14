use crisol_core::{BoxFuture, FieldKind, FieldValues, Value};
use crisol_orm::{DefaultsProvider, Environment, OrmError};
use serde_json::{Value as Json, json};

use crate::models::ConfigSettings;

/// A new settings record starts from the current settings, as `default_get` answers them.
pub struct CurrentSettingsDefaults;

impl CurrentSettingsDefaults {
    async fn current(environment: &mut Environment) -> Result<FieldValues, OrmError> {
        let registry = environment.registry().clone();
        let schema = registry.model(ConfigSettings::NAME)?;
        let answered = environment
            .browse(ConfigSettings::NAME, Vec::new())
            .call(environment, "default_get", json!({}))
            .await?;
        let mut values = FieldValues::new();
        if let Json::Object(current) = answered {
            for (field_name, json) in &current {
                if let Ok(field) = schema.field(field_name)
                    && field.accepts_writes()
                    && (field.has_column() || matches!(field.kind, FieldKind::Many2many { .. }))
                {
                    values.insert(field_name, Value::from_json(&field.kind, json)?);
                }
            }
        }
        Ok(values)
    }
}

impl DefaultsProvider for CurrentSettingsDefaults {
    fn defaults<'a>(
        &'a self,
        environment: &'a mut Environment,
        model: &'a str,
    ) -> BoxFuture<'a, Result<FieldValues, OrmError>> {
        Box::pin(async move {
            if model == ConfigSettings::NAME {
                Self::current(environment).await
            } else {
                Ok(FieldValues::new())
            }
        })
    }
}
