use serde_json::{Map, Value as Json, json};

use crate::openapi::OpenApiSchemas;

pub(crate) struct SessionSchemas;

impl SessionSchemas {
    pub(crate) fn insert(schemas: &mut Map<String, Json>) {
        schemas.insert("LoginRequest".to_owned(), json!({
                "type": "object", "required": ["login", "password"],
                "properties": { "login": { "type": "string" }, "password": { "type": "string", "format": "password" } }
            }));
        schemas.insert(
            "Company".to_owned(),
            json!({
                "type": "object", "required": ["id", "name"],
                "properties": {
                    "id": { "type": "integer" },
                    "name": { "type": "string" },
                    "parent_id": { "type": ["integer", "null"], "description": "Parent company of a branch" }
                }
            }),
        );
        schemas.insert("SessionInfo".to_owned(), json!({
                "type": "object", "required": ["user", "company", "companies", "active_company_ids", "groups", "lang_parameters", "modules"],
                "properties": {
                    "user": {
                        "type": "object", "required": ["id", "name", "login", "lang"],
                        "properties": { "id": { "type": "integer" }, "name": { "type": "string" }, "login": { "type": "string" }, "lang": { "type": "string" } }
                    },
                    "company": OpenApiSchemas::reference("Company"),
                    "companies": { "type": "array", "items": OpenApiSchemas::reference("Company"), "description": "Companies the user may work in" },
                    "active_company_ids": { "type": "array", "items": { "type": "integer" }, "description": "Companies of this request, the current one first, chosen with the X-Crisol-Companies header" },
                    "groups": { "type": "array", "items": { "type": "string" }, "description": "External identifiers of the user's groups" },
                    "lang_parameters": {
                        "type": "object", "required": ["date_format", "time_format"],
                        "properties": { "date_format": { "type": "string" }, "time_format": { "type": "string" } },
                        "description": "strftime formats of the user's language"
                    },
                    "modules": { "type": "array", "items": { "type": "string" }, "description": "Installed modules in load order" }
                }
            }));
        schemas.insert("SecondFactorDue".to_owned(), json!({
                "type": "object", "required": ["mfa"],
                "description": "The session waits for its second factor (POST /api/v1/session/mfa)",
                "properties": {
                    "mfa": { "type": "string", "description": "The kind of second factor: totp, totp_mail" },
                    "error": { "type": "string", "description": "Why the code could not be sent" }
                }
            }));
        schemas.insert("SessionAnswer".to_owned(), json!({ "oneOf": [OpenApiSchemas::reference("SessionInfo"), OpenApiSchemas::reference("SecondFactorDue")] }));
    }
}
