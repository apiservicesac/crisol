use axum::Json;
use serde_json::Value as JsonValue;

use crate::ApiError;

pub(crate) type ApiResult = Result<Json<JsonValue>, ApiError>;
