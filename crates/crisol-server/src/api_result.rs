use axum::Json;
use serde_json::Value as JsonValue;

use crate::ApiError;

/// What a JSON endpoint answers: its body, or the error the client gets.
pub(crate) type ApiResult = Result<Json<JsonValue>, ApiError>;
