use serde_json::Value as Json;

use super::RouteCookie;

/// What a module route answers. The server turns it into HTTP and keeps
/// the session handling to itself: a route proves who the user is, the
/// server opens the session and sets its cookie.
#[derive(Debug, Clone, PartialEq)]
pub enum RouteResponse {
    /// 200 with the JSON; the transaction commits.
    Json(Json),
    /// 204; the transaction commits.
    NoContent,
    /// 404 with the message; the transaction rolls back.
    NotFound(String),
    /// 422 with the message for the user; the transaction commits, so what
    /// the route counted (a wrong code) stays counted.
    Refused(String),
    /// The user proved their password (a signup link): the server asks for
    /// the second factor when one is due, or opens their session.
    SignIn { user_id: i64 },
    /// The pending session gave its second factor: the server completes it
    /// and sets the cookies, the route's one (a trusted browser) included.
    SessionCompleted { cookies: Vec<RouteCookie> },
}
