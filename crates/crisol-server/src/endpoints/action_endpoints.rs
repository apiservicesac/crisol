use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use serde_json::Value as JsonValue;

use crate::request_scope::RequestScope;
use crate::serialization::WindowActionReader;
use crate::{ApiError, ServerState};

/// `GET /actions`: every window action the user may open, menu or not, so
/// the web client resolves any URL path to its action.
pub(crate) struct ActionEndpoints;

impl ActionEndpoints {
    pub(crate) async fn list(
        State(state): State<ServerState>,
        headers: HeaderMap,
    ) -> Result<Json<JsonValue>, ApiError> {
        let mut scope = RequestScope::open(&state, &headers).await?;
        let actions = WindowActionReader::readable(&mut scope).await?;
        scope.commit().await?;
        Ok(Json(JsonValue::Array(actions.into_values().collect())))
    }
}
