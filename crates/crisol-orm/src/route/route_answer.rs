use serde_json::Value as Json;

/// What a module route answers when it succeeds, for the OpenAPI document.
#[derive(Debug, Clone, PartialEq)]
pub enum RouteAnswer {
    /// 200 with JSON of this schema (`RouteResponse::Json`).
    Json(Json),
    /// 204 (`RouteResponse::NoContent`, and every route that runs after
    /// answering).
    NoContent,
    /// 200 with the session, or the second factor still due: the server
    /// signs the user in (`RouteResponse::SignIn`, `SessionCompleted`).
    Session,
}
