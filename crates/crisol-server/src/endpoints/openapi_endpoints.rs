use axum::Json;
use axum::extract::State;
use serde_json::Value as JsonValue;

use crate::{OpenApiDocument, ServerState};

/// `GET /api/openapi.json`: the API and the routes of the installed modules.
pub(crate) struct OpenApiEndpoints;

impl OpenApiEndpoints {
    pub(crate) async fn document(State(state): State<ServerState>) -> Json<JsonValue> {
        Json(OpenApiDocument::of(&state.registry.current()))
    }
}
