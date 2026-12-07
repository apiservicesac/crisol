use axum::Json;
use serde_json::Value as JsonValue;

use crate::ApiResult;
use crate::request_scope::RequestScope;
use crate::views::WindowActionReader;

/// `GET /actions`: every window action the user may open, menu or not, so
/// the web client resolves any URL path to its action.
pub(crate) struct ActionEndpoints;

impl ActionEndpoints {
    pub(crate) async fn list(mut scope: RequestScope) -> ApiResult {
        let actions = WindowActionReader::readable(&mut scope).await?;
        scope.commit().await?;
        Ok(Json(JsonValue::Array(actions.into_values().collect())))
    }
}
