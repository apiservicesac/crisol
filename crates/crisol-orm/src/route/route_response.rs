use serde_json::Value as Json;

use super::RouteCookie;

#[derive(Debug, Clone, PartialEq)]
pub enum RouteResponse {
    Json(Json),
    NoContent,
    NotFound(String),
    Refused(String),
    SignIn { user_id: i64 },
    SessionCompleted { cookies: Vec<RouteCookie> },
}
