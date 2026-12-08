use crisol_core::{BoxFuture, FieldValues, Value};
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver};

use crate::models::Language;

/// Turning languages on (`res.lang`, `active = true`) loads the terms of
/// every installed module for them, like Odoo's `_activate_lang`, whatever
/// writes it.
pub struct LanguageActivation;

impl LanguageActivation {
    pub const ACTIVE_FIELD: &'static str = "active";

    async fn activate(
        environment: &mut Environment,
        previous: &[FieldValues],
        values: &FieldValues,
    ) -> Result<(), OrmError> {
        if values.get(Self::ACTIVE_FIELD) != Some(&Value::Boolean(true)) {
            return Ok(());
        }
        let Some(loader) = environment.services().language_loader.clone() else {
            return Ok(());
        };
        let turned_on: Vec<i64> = previous
            .iter()
            .filter(|row| row.get(Self::ACTIVE_FIELD) != Some(&Value::Boolean(true)))
            .filter_map(|row| row.get("id").and_then(Value::as_integer))
            .collect();
        if turned_on.is_empty() {
            return Ok(());
        }
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Language::NAME, turned_on)
                    .read(environment, &["code"])
                    .await
            })
            .await?;
        let codes: Vec<String> = rows
            .iter()
            .filter_map(|row| row.get("code").and_then(Value::as_text))
            .map(str::to_owned)
            .collect();
        loader.load(environment, &codes).await
    }
}

impl RecordObserver for LanguageActivation {
    fn observes(&self, schema: &ModelSchema) -> bool {
        schema.name == Language::NAME
    }

    fn previous_fields(&self, _schema: &ModelSchema) -> Vec<String> {
        vec![Self::ACTIVE_FIELD.to_owned()]
    }

    fn created<'a>(
        &'a self,
        _environment: &'a mut Environment,
        _model: &'a str,
        _ids: &'a [i64],
        _values: &'a [FieldValues],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async { Ok(()) })
    }

    fn written<'a>(
        &'a self,
        environment: &'a mut Environment,
        _model: &'a str,
        previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::activate(environment, previous, values))
    }

    fn unlinking<'a>(
        &'a self,
        _environment: &'a mut Environment,
        _model: &'a str,
        _ids: &'a [i64],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async { Ok(()) })
    }
}
