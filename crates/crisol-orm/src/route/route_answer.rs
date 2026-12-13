use serde_json::Value as Json;

#[derive(Debug, Clone, PartialEq)]
pub enum RouteAnswer {
    Json(Json),
    NoContent,
    Session,
    File { accepted: Option<Json> },
}
