use serde_json::Value as Json;

use super::RouteAnswer;

#[derive(Debug, Clone, PartialEq)]
pub struct RouteContract {
    pub request: Option<Json>,
    pub answer: RouteAnswer,
    pub refusals: Vec<u16>,
}

impl RouteContract {
    pub fn new(request: Option<Json>, answer: RouteAnswer) -> Self {
        Self {
            request,
            answer,
            refusals: Vec::new(),
        }
    }

    pub fn refusing(mut self, statuses: &[u16]) -> Self {
        self.refusals = statuses.to_vec();
        self
    }
}
