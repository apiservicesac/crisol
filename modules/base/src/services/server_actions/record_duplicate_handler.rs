use crisol_core::{BoxFuture, FieldValues, Value};
use crisol_orm::{Environment, OrmError};
use serde_json::Value as Json;

use super::{RecordLink, ServerActionHandler};

pub struct RecordDuplicateHandler;

impl RecordDuplicateHandler {
    async fn duplicate(
        environment: &mut Environment,
        action: &FieldValues,
        model: &str,
        ids: &[i64],
    ) -> Result<Option<Json>, OrmError> {
        let target = action
            .get("crud_model_name")
            .and_then(Value::as_text)
            .map(str::to_owned);
        let source = action.get("resource_id").and_then(Value::as_integer);
        let (Some(target), Some(source)) = (target, source) else {
            return Ok(None);
        };
        let copies = environment
            .browse(&target, vec![source])
            .copy(environment, &FieldValues::new())
            .await?;
        if let Some(created) = copies.ids().first().copied() {
            RecordLink::attach(environment, action, model, ids, created).await?;
        }
        Ok(None)
    }
}

impl ServerActionHandler for RecordDuplicateHandler {
    fn state(&self) -> &'static str {
        "object_copy"
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        action: &'a FieldValues,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<Option<Json>, OrmError>> {
        Box::pin(Self::duplicate(environment, action, model, ids))
    }
}
