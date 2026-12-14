use serde_json::{Map, Value as Json, json};

use crate::openapi::OpenApiSchemas;

pub(crate) struct RecordSchemas;

impl RecordSchemas {
    pub(crate) fn insert(schemas: &mut Map<String, Json>) {
        schemas.insert("Domain".to_owned(), json!({
                "type": "array",
                "description": "A domain: conditions [field, operator, value] and the prefix operators \"&\", \"|\", \"!\"",
                "items": { "oneOf": [{ "type": "string", "enum": ["&", "|", "!"] }, { "type": "array", "minItems": 3, "maxItems": 3 }] }
            }));
        schemas.insert("RequestContext".to_owned(), json!({
                "type": "object",
                "properties": { "active_test": { "type": "boolean", "description": "false: archived records are found too" } }
            }));
        schemas.insert("Record".to_owned(), json!({
                "type": "object", "required": ["id"],
                "description": "Values in response encoding: empty values false, many2one [id, name], x2many id lists, monetary decimal strings",
                "properties": { "id": { "type": "integer" } },
                "additionalProperties": true
            }));
        schemas.insert(
            "Records".to_owned(),
            json!({
                "type": "object", "required": ["records"],
                "properties": { "records": { "type": "array", "items": OpenApiSchemas::reference("Record") } }
            }),
        );
        schemas.insert("SearchReadRequest".to_owned(), json!({
                "type": "object",
                "properties": {
                    "domain": OpenApiSchemas::reference("Domain"),
                    "fields": OpenApiSchemas::strings(),
                    "order": { "type": "string", "example": "name, id desc" },
                    "limit": { "type": "integer", "maximum": 2000 },
                    "offset": { "type": "integer" },
                    "count_limit": { "type": "integer", "description": "Count the total up to this many records only" },
                    "context": OpenApiSchemas::reference("RequestContext")
                }
            }));
        schemas.insert("SearchReadAnswer".to_owned(), json!({
                "type": "object", "required": ["records", "total", "total_limited"],
                "properties": {
                    "records": { "type": "array", "items": OpenApiSchemas::reference("Record") },
                    "total": { "type": "integer" },
                    "total_limited": { "type": "boolean", "description": "true when more records match than count_limit" }
                }
            }));
        schemas.insert("ReadRequest".to_owned(), json!({
                "type": "object", "required": ["ids"],
                "properties": { "ids": OpenApiSchemas::ids(), "fields": { "type": "array", "items": { "type": "string" }, "description": "Empty: every readable field" } }
            }));
        schemas.insert(
            "CreateRequest".to_owned(),
            json!({
                "type": "object", "required": ["values"],
                "properties": { "values": OpenApiSchemas::values(), "fields": { "type": "array", "items": { "type": "string" }, "description": "Fields of the created record to answer, read in the same transaction" } }
            }),
        );
        schemas.insert("CreateAnswer".to_owned(), json!({
                "type": "object", "required": ["id"],
                "properties": { "id": { "type": "integer" }, "record": { "type": "object", "description": "The created record, when fields were asked" } }
            }));
        schemas.insert("WriteRequest".to_owned(), json!({ "type": "object", "required": ["ids", "values"], "properties": { "ids": OpenApiSchemas::ids(), "values": OpenApiSchemas::values() } }));
        schemas.insert(
            "IdsRequest".to_owned(),
            json!({ "type": "object", "required": ["ids"], "properties": { "ids": OpenApiSchemas::ids() } }),
        );
        schemas.insert(
            "CopyRequest".to_owned(),
            json!({
                "type": "object", "required": ["ids"],
                "properties": { "ids": OpenApiSchemas::ids(), "default": OpenApiSchemas::values() }
            }),
        );
        schemas.insert("CopyAnswer".to_owned(), json!({ "type": "object", "required": ["ids"], "properties": { "ids": OpenApiSchemas::ids() } }));
        schemas.insert("Done".to_owned(), json!({ "type": "object", "required": ["ok"], "properties": { "ok": { "const": true } } }));
        schemas.insert("OnchangeRequest".to_owned(), json!({
                "type": "object", "required": ["values"],
                "properties": {
                    "values": OpenApiSchemas::values(),
                    "field": { "type": "string", "description": "The field that changed; none for a new record's defaults" }
                }
            }));
        schemas.insert("OnchangeAnswer".to_owned(), json!({
                "type": "object", "required": ["values"],
                "properties": { "values": { "type": "object", "additionalProperties": true, "description": "The fields whose value changes, in response encoding" } }
            }));
        schemas.insert(
            "NameSearchRequest".to_owned(),
            json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string" },
                    "limit": { "type": "integer", "default": 8 },
                    "context": OpenApiSchemas::reference("RequestContext")
                }
            }),
        );
        schemas.insert("NameSearchAnswer".to_owned(), json!({
                "type": "object", "required": ["results"],
                "properties": { "results": { "type": "array", "items": { "type": "array", "prefixItems": [{ "type": "integer" }, { "type": "string" }], "minItems": 2, "maxItems": 2 } } }
            }));
        schemas.insert(
            "ReadGroupRequest".to_owned(),
            json!({
                "type": "object", "required": ["groupby"],
                "properties": {
                    "domain": OpenApiSchemas::reference("Domain"),
                    "groupby": { "type": "string", "example": "date_order:month" },
                    "aggregates": OpenApiSchemas::strings(),
                    "context": OpenApiSchemas::reference("RequestContext")
                }
            }),
        );
        schemas.insert("ReadGroupAnswer".to_owned(), json!({
                "type": "object", "required": ["groups", "totals"],
                "properties": {
                    "groups": { "type": "array", "items": {
                        "type": "object", "required": ["value", "label", "count", "aggregates", "domain"],
                        "properties": {
                            "value": { "description": "The group's value: [id, name] for a many2one, false when empty" },
                            "label": { "type": "string" },
                            "count": { "type": "integer" },
                            "aggregates": { "type": "object", "additionalProperties": { "type": ["number", "string"], "description": "A sum; monetary ones are decimal strings" } },
                            "domain": OpenApiSchemas::reference("Domain")
                        }
                    } },
                    "totals": {
                        "type": "object", "required": ["count", "aggregates"],
                        "properties": { "count": { "type": "integer" }, "aggregates": { "type": "object", "additionalProperties": { "type": ["number", "string"], "description": "A sum; monetary ones are decimal strings" } } }
                    }
                }
            }));
        schemas.insert(
            "GroupCombinationsRequest".to_owned(),
            json!({
                "type": "object",
                "properties": {
                    "domain": OpenApiSchemas::reference("Domain"),
                    "groupby": { "type": "array", "items": { "type": "string" }, "example": ["country_id", "date_order:month"], "description": "Empty: the totals as one group" },
                    "aggregates": OpenApiSchemas::strings(),
                    "context": OpenApiSchemas::reference("RequestContext")
                }
            }),
        );
        schemas.insert("GroupCombinationsAnswer".to_owned(), json!({
                "type": "object", "required": ["groups"],
                "properties": {
                    "groups": { "type": "array", "items": {
                        "type": "object", "required": ["values", "labels", "count", "aggregates", "domain"],
                        "properties": {
                            "values": { "type": "array", "description": "One value per field of groupby: [id, name] for a many2one, false when empty" },
                            "labels": { "type": "array", "items": { "type": "string" } },
                            "count": { "type": "integer" },
                            "aggregates": { "type": "object", "additionalProperties": { "type": ["number", "string"], "description": "A sum; monetary ones are decimal strings" } },
                            "domain": OpenApiSchemas::reference("Domain")
                        }
                    } }
                }
            }));
        schemas.insert("ExportRequest".to_owned(), json!({ "type": "object", "required": ["ids", "fields"], "properties": { "ids": OpenApiSchemas::ids(), "fields": OpenApiSchemas::strings() } }));
        schemas.insert(
            "ImportRequest".to_owned(),
            json!({
                "type": "object", "required": ["rows"],
                "properties": { "rows": { "type": "array", "items": OpenApiSchemas::values() } }
            }),
        );
        schemas.insert(
            "ImportAnswer".to_owned(),
            json!({ "type": "object", "required": ["ids"], "properties": { "ids": OpenApiSchemas::ids() } }),
        );
        schemas.insert("CallRequest".to_owned(), json!({
                "type": "object",
                "properties": { "ids": OpenApiSchemas::ids(), "arguments": { "description": "What the method reads, usually an object" } }
            }));
        schemas.insert("CallAnswer".to_owned(), json!({
                "type": "object", "required": ["result"],
                "properties": { "result": { "description": "What the method answers: a value, an action to follow, false" } }
            }));
    }
}
