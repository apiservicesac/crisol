use serde_json::{Map, Value as Json, json};

use super::OpenApiSchemas;

/// One operation of the OpenAPI document, built step by step. It needs a
/// session or an API key unless `public`, and every operation may answer
/// 500.
pub(crate) struct OpenApiOperation {
    summary: String,
    security: Option<Json>,
    parameters: Vec<Json>,
    request_body: Option<Json>,
    responses: Map<String, Json>,
}

impl OpenApiOperation {
    pub(crate) fn new(summary: &str) -> Self {
        Self {
            summary: summary.to_owned(),
            security: None,
            parameters: Vec::new(),
            request_body: None,
            responses: Map::new(),
        }
    }

    /// Without a session: login, signup links.
    pub(crate) fn public(mut self) -> Self {
        self.security = Some(json!([]));
        self
    }

    /// With or without a session: public attachments and access tokens.
    pub(crate) fn session_optional(mut self) -> Self {
        self.security =
            Some(json!([{}, { OpenApiSchemas::SESSION: [] }, { OpenApiSchemas::API_KEY: [] }]));
        self
    }

    /// With a session still waiting for its second factor.
    pub(crate) fn pending_session(mut self) -> Self {
        self.security = Some(json!([{ OpenApiSchemas::SESSION: [] }]));
        self.refusing(&[401])
    }

    pub(crate) fn parameter(mut self, parameter: Json) -> Self {
        self.parameters.push(parameter);
        self
    }

    /// A query parameter.
    pub(crate) fn query(self, name: &str, required: bool, schema: Json, description: &str) -> Self {
        self.parameter(json!({ "name": name, "in": "query", "required": required, "schema": schema, "description": description }))
    }

    /// A path parameter.
    pub(crate) fn path(self, name: &str, schema: Json) -> Self {
        self.parameter(json!({ "name": name, "in": "path", "required": true, "schema": schema }))
    }

    /// A JSON body of the component schema `name`.
    pub(crate) fn body(self, name: &str) -> Self {
        self.body_schema("application/json", OpenApiSchemas::reference(name))
    }

    pub(crate) fn body_schema(mut self, content_type: &str, schema: Json) -> Self {
        self.request_body =
            Some(json!({ "required": true, "content": { content_type: { "schema": schema } } }));
        self
    }

    /// 200 with JSON of the component schema `name`.
    pub(crate) fn answer(self, description: &str, name: &str) -> Self {
        self.answer_schema(200, description, OpenApiSchemas::reference(name))
    }

    /// `status` with JSON of `schema`.
    pub(crate) fn answer_schema(mut self, status: u16, description: &str, schema: Json) -> Self {
        self.responses.insert(
            status.to_string(),
            json!({ "description": description, "content": { "application/json": { "schema": schema } } }),
        );
        self
    }

    /// `status` without a body.
    pub(crate) fn answer_empty(mut self, status: u16, description: &str) -> Self {
        self.responses
            .insert(status.to_string(), json!({ "description": description }));
        self
    }

    /// 200 with a file of any type.
    pub(crate) fn answer_file(mut self, description: &str) -> Self {
        self.responses.insert(
            "200".to_owned(),
            json!({ "description": description, "content": { "*/*": { "schema": { "type": "string", "format": "binary" } } } }),
        );
        self
    }

    /// The error answers of these statuses (`{"error": {"code", "message"}}`).
    pub(crate) fn refusing(mut self, statuses: &[u16]) -> Self {
        for status in statuses {
            self.responses
                .insert(status.to_string(), OpenApiSchemas::error_response(*status));
        }
        self
    }

    pub(crate) fn into_json(self) -> Json {
        let authenticated = self.security.is_none();
        let mut responses = self.responses;
        if authenticated {
            responses.insert("401".to_owned(), OpenApiSchemas::error_response(401));
        }
        responses.insert("500".to_owned(), OpenApiSchemas::error_response(500));
        let mut operation = Map::new();
        operation.insert("summary".to_owned(), Json::String(self.summary));
        let mut parameters = self.parameters;
        if authenticated {
            parameters.push(json!({ "$ref": "#/components/parameters/SimulateUser" }));
        }
        if !parameters.is_empty() {
            operation.insert("parameters".to_owned(), Json::Array(parameters));
        }
        if let Some(security) = self.security {
            operation.insert("security".to_owned(), security);
        }
        if let Some(body) = self.request_body {
            operation.insert("requestBody".to_owned(), body);
        }
        operation.insert("responses".to_owned(), Json::Object(responses));
        Json::Object(operation)
    }
}
