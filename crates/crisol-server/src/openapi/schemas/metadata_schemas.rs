use serde_json::{Map, Value as Json, json};

use crate::openapi::OpenApiSchemas;

pub(crate) struct MetadataSchemas;

impl MetadataSchemas {
    pub(crate) fn insert(schemas: &mut Map<String, Json>) {
        schemas.insert("FieldMetadata".to_owned(), json!({
                "type": "object", "required": ["type", "string"],
                "additionalProperties": true,
                "properties": {
                    "type": { "type": "string", "enum": ["char", "text", "html", "boolean", "integer", "float", "monetary", "date", "datetime", "selection", "json", "properties", "binary", "image", "many2one", "one2many", "many2many"] },
                    "string": { "type": "string" },
                    "help": OpenApiSchemas::text_or_false(),
                    "required": { "type": "boolean" },
                    "readonly": { "type": "boolean" },
                    "relation": { "type": "string" },
                    "relation_field": { "type": "string" },
                    "selection": { "type": "array", "items": { "type": "array", "items": { "type": "string" }, "minItems": 2, "maxItems": 2 } },
                    "depends": OpenApiSchemas::strings(),
                    "store": { "type": "boolean" },
                    "onchange": { "type": "boolean" },
                    "digits": { "type": "array", "items": { "type": "integer" }, "minItems": 2, "maxItems": 2 },
                    "currency_field": { "type": "string" }
                }
            }));
        schemas.insert(
            "Fields".to_owned(),
            json!({ "type": "object", "additionalProperties": OpenApiSchemas::reference("FieldMetadata") }),
        );
        schemas.insert("ArchNode".to_owned(), json!({
                "oneOf": [
                    {
                        "type": "object", "required": ["tag", "attrs", "children"],
                        "properties": {
                            "tag": { "type": "string" },
                            "attrs": { "type": "object", "additionalProperties": { "type": "string" }, "description": "Modifiers (invisible, readonly, required…) hold a compiled expression as JSON text" },
                            "children": { "type": "array", "items": OpenApiSchemas::reference("ArchNode") }
                        }
                    },
                    { "type": "object", "required": ["text"], "properties": { "text": { "type": "string" } } }
                ]
            }));
        schemas.insert(
            "View".to_owned(),
            json!({
                "type": "object", "required": ["xml_id", "arch"],
                "properties": { "xml_id": OpenApiSchemas::text_or_false(), "arch": OpenApiSchemas::reference("ArchNode") }
            }),
        );
    }
}
