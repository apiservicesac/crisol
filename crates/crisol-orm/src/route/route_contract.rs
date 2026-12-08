use serde_json::Value as Json;

use super::RouteAnswer;

/// What a module route reads and answers, described in the API's OpenAPI
/// document (`GET /api/openapi.json`) beside the generic endpoints.
#[derive(Debug, Clone, PartialEq)]
pub struct RouteContract {
    /// The JSON schema of what the route reads: the body of a `POST`, the
    /// query of a `GET` (each property one query parameter); `None` when it
    /// reads nothing.
    pub request: Option<Json>,
    pub answer: RouteAnswer,
    /// The refusals the route itself answers: 404 (`RouteResponse::NotFound`),
    /// 422 (`RouteResponse::Refused`). The server adds its own (401, 429…).
    pub refusals: Vec<u16>,
}

impl RouteContract {
    /// A route answering `answer` from `request`, refusing nothing.
    pub fn new(request: Option<Json>, answer: RouteAnswer) -> Self {
        Self {
            request,
            answer,
            refusals: Vec::new(),
        }
    }

    /// The refusals the route answers, in status order.
    pub fn refusing(mut self, statuses: &[u16]) -> Self {
        self.refusals = statuses.to_vec();
        self
    }
}
