use serde_json::Value as Json;

use super::RouteAnswer;

#[derive(Debug, Clone, PartialEq)]
pub struct RouteContract {
    pub request: Option<Json>,
    pub answer: RouteAnswer,
    pub refusals: Vec<u16>,
    pub path_parameters: Vec<(String, Json)>,
}

impl RouteContract {
    pub fn new(request: Option<Json>, answer: RouteAnswer) -> Self {
        Self {
            request,
            answer,
            refusals: Vec::new(),
            path_parameters: Vec::new(),
        }
    }

    pub fn with_path_parameter(mut self, name: &str, schema: Json) -> Self {
        self.path_parameters.push((name.to_owned(), schema));
        self
    }

    pub fn refusing(mut self, statuses: &[u16]) -> Self {
        self.refusals = statuses.to_vec();
        self
    }
}
