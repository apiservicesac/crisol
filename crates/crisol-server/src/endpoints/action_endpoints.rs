use axum::Json;
use serde_json::Value as JsonValue;

use crate::ApiResult;
use crate::request_scope::RequestScope;
use crate::views::WindowActionReader;

pub(crate) struct ActionEndpoints;

impl ActionEndpoints {
    pub(crate) async fn list(mut scope: RequestScope) -> ApiResult {
        let actions = WindowActionReader::readable(&mut scope).await?;
        scope.commit().await?;
        Ok(Json(JsonValue::Array(actions.into_values().collect())))
    }
}
