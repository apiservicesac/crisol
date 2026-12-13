use crisol_core::typed::Selection;
use crisol_security::{AccessDecision, AccessReason};
use serde_json::{Map, Value as Json, json};

use crate::openapi::OpenApiSchemas;

pub(crate) struct PermissionSchemas;

impl PermissionSchemas {
    pub(crate) fn insert(schemas: &mut Map<String, Json>) {
        schemas.insert("Operation".to_owned(), json!({
                "type": "object", "required": ["name", "method", "description"],
                "properties": { "name": { "type": "string" }, "method": OpenApiSchemas::text_or_false(), "description": OpenApiSchemas::text_or_false() }
            }));
        schemas.insert("FieldLevels".to_owned(), json!({
                "type": "array", "description": "Restricted fields: [field, hidden | readonly]",
                "items": { "type": "array", "items": { "type": "string" }, "minItems": 2, "maxItems": 2 }
            }));
        schemas.insert("ExplainRequest".to_owned(), json!({
                "type": "object", "required": ["user_id", "model", "operation"],
                "properties": { "user_id": { "type": "integer" }, "model": { "type": "string" }, "operation": { "type": "string" }, "record_id": { "type": "integer" } }
            }));
        schemas.insert("Explanation".to_owned(), json!({
                "type": "object", "required": ["user_id", "model", "operation", "decision", "reason", "deciding_grant_ids", "grants", "fields"],
                "properties": {
                    "user_id": { "type": "integer" },
                    "model": { "type": "string" },
                    "operation": { "type": "string" },
                    "record_id": { "type": ["integer", "null"] },
                    "decision": { "type": "string", "enum": AccessDecision::VARIANTS },
                    "reason": { "type": "string", "enum": AccessReason::VARIANTS },
                    "deciding_grant_ids": OpenApiSchemas::ids(),
                    "grants": { "type": "array", "items": { "type": "object", "additionalProperties": true } },
                    "fields": OpenApiSchemas::reference("FieldLevels")
                }
            }));
        schemas.insert("SimulateRequest".to_owned(), json!({
                "type": "object", "required": ["user_id"],
                "properties": { "user_id": { "type": "integer" }, "models": { "type": "array", "items": { "type": "string" }, "description": "Empty: every model" } }
            }));
        schemas.insert("Simulation".to_owned(), json!({
                "type": "object", "required": ["user_id", "models"],
                "properties": {
                    "user_id": { "type": "integer" },
                    "models": { "type": "array", "items": {
                        "type": "object", "required": ["model", "operations", "limited", "fields"],
                        "properties": { "model": { "type": "string" }, "operations": OpenApiSchemas::strings(), "limited": OpenApiSchemas::strings(), "fields": OpenApiSchemas::reference("FieldLevels") }
                    } }
                }
            }));
        schemas.insert("GrantReview".to_owned(), json!({
                "type": "object", "required": ["grant_id", "condition", "uses_index", "total_cost", "scans"],
                "properties": {
                    "grant_id": { "type": "integer" },
                    "condition": { "type": "string", "description": "The SQL condition of the grant" },
                    "uses_index": { "type": "boolean" },
                    "total_cost": { "type": "number" },
                    "scans": { "type": "array", "items": { "type": "array", "items": { "type": "string" }, "minItems": 2, "maxItems": 2 } }
                }
            }));
    }
}
