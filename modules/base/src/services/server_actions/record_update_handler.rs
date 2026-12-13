use crisol_core::{BoxFuture, FieldValues, Value};
use crisol_orm::{Environment, OrmError};
use serde_json::Value as Json;

use super::{ActionFieldValue, ReflectedFieldName, ServerActionHandler};

pub struct RecordUpdateHandler;

impl RecordUpdateHandler {
    async fn update(
        environment: &mut Environment,
        action: &FieldValues,
        model: &str,
        ids: &[i64],
    ) -> Result<Option<Json>, OrmError> {
        let Some(field_name) =
            ReflectedFieldName::of(environment, action.get("update_field_id")).await?
        else {
            return Ok(None);
        };
        if ids.is_empty() {
            return Ok(None);
        }
        let registry = environment.registry().clone();
        let field = registry.model(model)?.field(&field_name)?;
        let text = action
            .get("value")
            .and_then(Value::as_text)
            .unwrap_or_default();
        let value = ActionFieldValue::parse(&field.kind, text)?;
        environment
            .browse(model, ids.to_vec())
            .write(environment, FieldValues::new().with(&field_name, value))
            .await?;
        Ok(None)
    }
}

impl ServerActionHandler for RecordUpdateHandler {
    fn state(&self) -> &'static str {
        "object_write"
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        action: &'a FieldValues,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<Option<Json>, OrmError>> {
        Box::pin(Self::update(environment, action, model, ids))
    }
}
