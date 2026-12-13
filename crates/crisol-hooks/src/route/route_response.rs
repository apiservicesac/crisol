use serde_json::Value as Json;

use super::{RouteCookie, RouteFile};

#[derive(Debug, Clone, PartialEq)]
pub enum RouteResponse {
    Json(Json),
    Accepted(Json),
    File(RouteFile),
    NoContent,
    BadRequest(String),
    NotFound(String),
    Refused(String),
    SignIn { user_id: i64 },
    SessionCompleted { cookies: Vec<RouteCookie> },
}
