use serde_json::{Map, Value as Json, json};

use super::schemas::{
    ContentSchemas, MetadataSchemas, PermissionSchemas, RecordSchemas, SessionSchemas,
};

pub(crate) struct OpenApiSchemas;

impl OpenApiSchemas {
    pub(crate) const SESSION: &'static str = "session";
    pub(crate) const API_KEY: &'static str = "apiKey";

    pub(crate) fn reference(name: &str) -> Json {
        json!({ "$ref": format!("#/components/schemas/{name}") })
    }

    pub(crate) fn error_response(status: u16) -> Json {
        let name = match status {
            400 => "BadRequest",
            401 => "NotAuthenticated",
            403 => "Forbidden",
            404 => "NotFound",
            413 => "PayloadTooLarge",
            422 => "Validation",
            429 => "TooManyRequests",
            _ => "Internal",
        };
        json!({ "$ref": format!("#/components/responses/{name}") })
    }

    pub(crate) fn ids() -> Json {
        json!({ "type": "array", "items": { "type": "integer" } })
    }

    pub(crate) fn strings() -> Json {
        json!({ "type": "array", "items": { "type": "string" } })
    }

    pub(crate) fn text_or_false() -> Json {
        json!({ "oneOf": [{ "type": "string" }, { "const": false }] })
    }

    pub(crate) fn values() -> Json {
        json!({
            "type": "object",
            "description": "Field values in request encoding: many2one an id, many2many the full id list, false clears",
            "additionalProperties": true
        })
    }

    pub(crate) fn components() -> Json {
        json!({
            "securitySchemes": {
                Self::SESSION: {
                    "type": "apiKey", "in": "cookie", "name": "crisol_session",
                    "description": "The session cookie POST /api/v1/session/login sets (HttpOnly, SameSite=Lax, Secure behind HTTPS)"
                },
                Self::API_KEY: {
                    "type": "http", "scheme": "bearer",
                    "description": "An API key made in My Preferences ▸ Security ▸ Add API Key: Authorization: Bearer <key>"
                }
            },
            "parameters": {
                "SimulateUser": {
                    "name": "X-Crisol-Simulate-User", "in": "header", "required": false,
                    "description": "Answer as this user (readers of crisol.grant only, whose groups the caller has); always rolled back",
                    "schema": { "type": "integer" }
                }
            },
            "responses": Self::error_responses(),
            "schemas": Self::schemas(),
        })
    }

    fn error_responses() -> Json {
        let error = |description: &str| json!({ "description": description, "content": { "application/json": { "schema": Self::reference("Error") } } });
        json!({
            "BadRequest": error("bad_request: malformed JSON, an invalid domain or parameter"),
            "NotAuthenticated": error("not_authenticated: no session, an expired one, or a session waiting for its second factor"),
            "Forbidden": error("access_denied, or cross_site_request for a change sent from another site"),
            "NotFound": error("not_found: an unknown model, method, view, record or link"),
            "PayloadTooLarge": error("payload_too_large: a file above crisol serve --max-upload-size"),
            "Validation": error("validation: a required field, a bad value, a constraint or a refusal of the route"),
            "TooManyRequests": error("too_many_requests: the sign-in limits"),
            "Internal": error("internal: the details go to the server log"),
        })
    }

    fn schemas() -> Json {
        let mut schemas = Map::new();
        schemas.insert("Error".to_owned(), json!({
                "type": "object", "required": ["error"],
                "properties": { "error": {
                    "type": "object", "required": ["code", "message"],
                    "properties": {
                        "code": { "type": "string", "enum": ["bad_request", "not_authenticated", "access_denied", "cross_site_request", "not_found", "payload_too_large", "validation", "too_many_requests", "internal"] },
                        "message": { "type": "string", "description": "In the user's language" }
                    }
                } }
            }));
        SessionSchemas::insert(&mut schemas);
        MetadataSchemas::insert(&mut schemas);
        RecordSchemas::insert(&mut schemas);
        PermissionSchemas::insert(&mut schemas);
        ContentSchemas::insert(&mut schemas);
        Json::Object(schemas)
    }
}
