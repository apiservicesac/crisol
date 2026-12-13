use crisol_core::{BoxFuture, FieldValues, Value};
use crisol_orm::{Environment, ModelSchema, OrmError};
use serde_json::Value as Json;

use super::{RecordLink, ServerActionHandler};

pub struct RecordCreateHandler;

impl RecordCreateHandler {
    async fn create(
        environment: &mut Environment,
        action: &FieldValues,
        model: &str,
        ids: &[i64],
    ) -> Result<Option<Json>, OrmError> {
        let Some(target) = action
            .get("crud_model_name")
            .and_then(Value::as_text)
            .map(str::to_owned)
        else {
            return Ok(None);
        };
        let registry = environment.registry().clone();
        let schema = registry.model(&target)?;
        let name_field = schema.rec_name().unwrap_or(ModelSchema::NAME).to_owned();
        let mut values = FieldValues::new();
        if let Some(name) = action
            .get("value")
            .and_then(Value::as_text)
            .filter(|name| !name.trim().is_empty())
            && schema.has_field(&name_field)
        {
            values.insert(&name_field, Value::Text(name.trim().to_owned()));
        }
        let created = environment.create(&target, vec![values]).await?.ids()[0];
        RecordLink::attach(environment, action, model, ids, created).await?;
        Ok(None)
    }
}

impl ServerActionHandler for RecordCreateHandler {
    fn state(&self) -> &'static str {
        "object_create"
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        action: &'a FieldValues,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<Option<Json>, OrmError>> {
        Box::pin(Self::create(environment, action, model, ids))
    }
}
