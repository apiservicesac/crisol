use crisol_core::{BoxFuture, FieldValues, Value};
use crisol_module_base::services::ServerActionHandler;
use crisol_orm::{Environment, OrmError};
use serde_json::Value as Json;

use crate::services::FollowerSubscriptions;

pub struct FollowersAddHandler;

impl FollowersAddHandler {
    async fn add(
        environment: &mut Environment,
        action: &FieldValues,
        model: &str,
        ids: &[i64],
    ) -> Result<Option<Json>, OrmError> {
        let Some(Value::Ids(partners)) = action.get("partner_ids") else {
            return Ok(None);
        };
        FollowerSubscriptions::subscribe(environment, model, ids, partners, None).await?;
        Ok(None)
    }
}

impl ServerActionHandler for FollowersAddHandler {
    fn state(&self) -> &'static str {
        "followers"
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        action: &'a FieldValues,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<Option<Json>, OrmError>> {
        Box::pin(Self::add(environment, action, model, ids))
    }
}
