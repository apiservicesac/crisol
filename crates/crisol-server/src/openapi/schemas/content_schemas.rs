use serde_json::{Map, Value as Json, json};

use crate::openapi::OpenApiSchemas;

pub(crate) struct ContentSchemas;

impl ContentSchemas {
    pub(crate) fn insert(schemas: &mut Map<String, Json>) {
        schemas.insert(
            "Upload".to_owned(),
            json!({
                "type": "object", "required": ["file"],
                "properties": {
                    "file": { "type": "array", "items": { "type": "string", "format": "binary" } },
                    "res_model": { "type": "string" },
                    "res_id": { "type": "integer" },
                    "description": { "type": "string" }
                }
            }),
        );
        schemas.insert("Attachment".to_owned(), json!({
                "type": "object", "required": ["id", "name", "mimetype", "file_size", "checksum", "res_model", "res_id", "type"],
                "properties": {
                    "id": { "type": "integer" }, "name": { "type": "string" }, "mimetype": { "type": "string" },
                    "file_size": { "type": "integer" }, "checksum": { "type": "string" },
                    "res_model": OpenApiSchemas::text_or_false(), "res_id": { "oneOf": [{ "type": "integer" }, { "const": false }] },
                    "type": { "type": "string", "enum": ["binary", "url"] }
                }
            }));
        schemas.insert("Attachments".to_owned(), json!({
                "type": "object", "required": ["attachments"],
                "properties": { "attachments": { "type": "array", "items": OpenApiSchemas::reference("Attachment") } }
            }));
        schemas.insert("StoredContent".to_owned(), json!({
                "type": "object", "required": ["checksum", "name", "mimetype", "file_size"],
                "properties": { "checksum": { "type": "string", "description": "SHA-256, to write on a binary or image field" }, "name": { "type": "string" }, "mimetype": { "type": "string" }, "file_size": { "type": "integer" } }
            }));
    }
}
