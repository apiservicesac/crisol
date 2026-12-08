use serde_json::{Map, Value as Json, json};

/// The `components` of the OpenAPI document: the JSON bodies of the
/// generic API (`docs/03-api.md`), its error answers and how to sign in.
pub(crate) struct OpenApiSchemas;

impl OpenApiSchemas {
    /// The session cookie scheme, as `security` names it.
    pub(crate) const SESSION: &'static str = "session";
    /// The API key scheme (`Authorization: Bearer`).
    pub(crate) const API_KEY: &'static str = "apiKey";

    /// A reference to the schema `name`.
    pub(crate) fn reference(name: &str) -> Json {
        json!({ "$ref": format!("#/components/schemas/{name}") })
    }

    /// The error answer of a status, by its `components.responses` name.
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

    /// One `json!` per schema: a single one would exceed the macro's recursion limit.
    fn schemas() -> Json {
        let ids = json!({ "type": "array", "items": { "type": "integer" } });
        let strings = json!({ "type": "array", "items": { "type": "string" } });
        let text_or_false = json!({ "oneOf": [{ "type": "string" }, { "const": false }] });
        let values = json!({
            "type": "object",
            "description": "Field values in request encoding: many2one an id, many2many the full id list, false clears",
            "additionalProperties": true
        });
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
        schemas.insert("LoginRequest".to_owned(), json!({
                "type": "object", "required": ["login", "password"],
                "properties": { "login": { "type": "string" }, "password": { "type": "string", "format": "password" } }
            }));
        schemas.insert(
            "Company".to_owned(),
            json!({
                "type": "object", "required": ["id", "name"],
                "properties": { "id": { "type": "integer" }, "name": { "type": "string" } }
            }),
        );
        schemas.insert("SessionInfo".to_owned(), json!({
                "type": "object", "required": ["user", "company", "companies", "groups", "lang_parameters", "modules"],
                "properties": {
                    "user": {
                        "type": "object", "required": ["id", "name", "login", "lang"],
                        "properties": { "id": { "type": "integer" }, "name": { "type": "string" }, "login": { "type": "string" }, "lang": { "type": "string" } }
                    },
                    "company": Self::reference("Company"),
                    "companies": { "type": "array", "items": Self::reference("Company") },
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
        schemas.insert("SessionAnswer".to_owned(), json!({ "oneOf": [Self::reference("SessionInfo"), Self::reference("SecondFactorDue")] }));
        schemas.insert("WindowAction".to_owned(), json!({
                "type": "object",
                "required": ["id", "xml_id", "path", "name", "model", "view_modes", "domain", "context", "target", "help", "binding_model"],
                "properties": {
                    "id": { "type": "integer" },
                    "xml_id": text_or_false,
                    "path": { "type": "string", "description": "The segment of the web client's URL" },
                    "name": { "type": "string" },
                    "model": { "type": "string" },
                    "view_modes": strings,
                    "domain": Self::reference("Domain"),
                    "context": { "type": "object" },
                    "target": { "type": "string", "enum": ["current", "new"] },
                    "help": text_or_false,
                    "binding_model": text_or_false
                }
            }));
        schemas.insert("Menu".to_owned(), json!({
                "type": "object", "required": ["id", "name", "sequence", "icon", "color", "action", "children"],
                "properties": {
                    "id": { "type": "integer" },
                    "name": { "type": "string" },
                    "sequence": { "type": "integer" },
                    "icon": { "type": ["string", "null"], "description": "A Lucide icon name, root menus only" },
                    "color": { "type": ["string", "null"], "description": "Hex color, root menus only" },
                    "action": { "oneOf": [Self::reference("WindowAction"), { "type": "null" }] },
                    "children": { "type": "array", "items": Self::reference("Menu") }
                }
            }));
        schemas.insert("FieldMetadata".to_owned(), json!({
                "type": "object", "required": ["type", "string"],
                "additionalProperties": true,
                "properties": {
                    "type": { "type": "string", "enum": ["char", "text", "html", "boolean", "integer", "float", "monetary", "date", "datetime", "selection", "json", "properties", "binary", "image", "many2one", "one2many", "many2many"] },
                    "string": { "type": "string" },
                    "help": text_or_false,
                    "required": { "type": "boolean" },
                    "readonly": { "type": "boolean" },
                    "relation": { "type": "string" },
                    "relation_field": { "type": "string" },
                    "selection": { "type": "array", "items": { "type": "array", "items": { "type": "string" }, "minItems": 2, "maxItems": 2 } },
                    "depends": strings,
                    "store": { "type": "boolean" },
                    "onchange": { "type": "boolean" },
                    "digits": { "type": "array", "items": { "type": "integer" }, "minItems": 2, "maxItems": 2 },
                    "currency_field": { "type": "string" }
                }
            }));
        schemas.insert(
            "Fields".to_owned(),
            json!({ "type": "object", "additionalProperties": Self::reference("FieldMetadata") }),
        );
        schemas.insert("ArchNode".to_owned(), json!({
                "oneOf": [
                    {
                        "type": "object", "required": ["tag", "attrs", "children"],
                        "properties": {
                            "tag": { "type": "string" },
                            "attrs": { "type": "object", "additionalProperties": { "type": "string" }, "description": "Modifiers (invisible, readonly, required…) hold a compiled expression as JSON text" },
                            "children": { "type": "array", "items": Self::reference("ArchNode") }
                        }
                    },
                    { "type": "object", "required": ["text"], "properties": { "text": { "type": "string" } } }
                ]
            }));
        schemas.insert(
            "View".to_owned(),
            json!({
                "type": "object", "required": ["xml_id", "arch"],
                "properties": { "xml_id": text_or_false, "arch": Self::reference("ArchNode") }
            }),
        );
        schemas.insert("Domain".to_owned(), json!({
                "type": "array",
                "description": "An Odoo domain: conditions [field, operator, value] and the prefix operators \"&\", \"|\", \"!\"",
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
                "properties": { "records": { "type": "array", "items": Self::reference("Record") } }
            }),
        );
        schemas.insert("SearchReadRequest".to_owned(), json!({
                "type": "object",
                "properties": {
                    "domain": Self::reference("Domain"),
                    "fields": strings,
                    "order": { "type": "string", "example": "name, id desc" },
                    "limit": { "type": "integer", "maximum": 2000 },
                    "offset": { "type": "integer" },
                    "count_limit": { "type": "integer", "description": "Count the total up to this many records only" },
                    "context": Self::reference("RequestContext")
                }
            }));
        schemas.insert("SearchReadAnswer".to_owned(), json!({
                "type": "object", "required": ["records", "total", "total_limited"],
                "properties": {
                    "records": { "type": "array", "items": Self::reference("Record") },
                    "total": { "type": "integer" },
                    "total_limited": { "type": "boolean", "description": "true when more records match than count_limit" }
                }
            }));
        schemas.insert("ReadRequest".to_owned(), json!({
                "type": "object", "required": ["ids"],
                "properties": { "ids": ids, "fields": { "type": "array", "items": { "type": "string" }, "description": "Empty: every readable field" } }
            }));
        schemas.insert(
            "CreateRequest".to_owned(),
            json!({ "type": "object", "required": ["values"], "properties": { "values": values } }),
        );
        schemas.insert("CreateAnswer".to_owned(), json!({ "type": "object", "required": ["id"], "properties": { "id": { "type": "integer" } } }));
        schemas.insert("WriteRequest".to_owned(), json!({ "type": "object", "required": ["ids", "values"], "properties": { "ids": ids, "values": values } }));
        schemas.insert(
            "IdsRequest".to_owned(),
            json!({ "type": "object", "required": ["ids"], "properties": { "ids": ids } }),
        );
        schemas.insert("Done".to_owned(), json!({ "type": "object", "required": ["ok"], "properties": { "ok": { "const": true } } }));
        schemas.insert("OnchangeRequest".to_owned(), json!({
                "type": "object", "required": ["values"],
                "properties": {
                    "values": values,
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
                    "context": Self::reference("RequestContext")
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
                    "domain": Self::reference("Domain"),
                    "groupby": { "type": "string", "example": "date_order:month" },
                    "aggregates": strings,
                    "context": Self::reference("RequestContext")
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
                            "aggregates": { "type": "object", "additionalProperties": { "type": "number" } },
                            "domain": Self::reference("Domain")
                        }
                    } },
                    "totals": {
                        "type": "object", "required": ["count", "aggregates"],
                        "properties": { "count": { "type": "integer" }, "aggregates": { "type": "object", "additionalProperties": { "type": "number" } } }
                    }
                }
            }));
        schemas.insert("ExportRequest".to_owned(), json!({ "type": "object", "required": ["ids", "fields"], "properties": { "ids": ids, "fields": strings } }));
        schemas.insert(
            "ImportRequest".to_owned(),
            json!({
                "type": "object", "required": ["rows"],
                "properties": { "rows": { "type": "array", "items": values } }
            }),
        );
        schemas.insert(
            "ImportAnswer".to_owned(),
            json!({ "type": "object", "required": ["ids"], "properties": { "ids": ids } }),
        );
        schemas.insert("CallRequest".to_owned(), json!({
                "type": "object",
                "properties": { "ids": ids, "arguments": { "description": "What the method reads, usually an object" } }
            }));
        schemas.insert("CallAnswer".to_owned(), json!({
                "type": "object", "required": ["result"],
                "properties": { "result": { "description": "What the method answers: a value, an action to follow, false" } }
            }));
        schemas.insert("Operation".to_owned(), json!({
                "type": "object", "required": ["name", "method", "description"],
                "properties": { "name": { "type": "string" }, "method": text_or_false, "description": text_or_false }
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
                    "decision": { "type": "string", "enum": ["allowed", "denied"] },
                    "reason": { "type": "string", "enum": ["granted", "no_grant", "prohibited", "outside_scope", "company"] },
                    "deciding_grant_ids": ids,
                    "grants": { "type": "array", "items": { "type": "object", "additionalProperties": true } },
                    "fields": Self::reference("FieldLevels")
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
                        "properties": { "model": { "type": "string" }, "operations": strings, "limited": strings, "fields": Self::reference("FieldLevels") }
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
        schemas.insert("Group".to_owned(), json!({
                "type": "object", "required": ["id", "name", "comment", "share", "implied_ids"],
                "properties": { "id": { "type": "integer" }, "name": text_or_false, "comment": text_or_false, "share": { "type": "boolean" }, "implied_ids": ids }
            }));
        schemas.insert("Privileges".to_owned(), json!({
                "type": "object", "required": ["categories", "other_groups"],
                "properties": {
                    "categories": { "type": "array", "items": {
                        "type": "object", "required": ["id", "name", "privileges"],
                        "properties": {
                            "id": { "type": "integer" },
                            "name": text_or_false,
                            "privileges": { "type": "array", "items": {
                                "type": "object", "required": ["id", "name", "description", "placeholder", "groups"],
                                "properties": {
                                    "id": { "type": "integer" }, "name": text_or_false, "description": text_or_false, "placeholder": text_or_false,
                                    "groups": { "type": "array", "items": Self::reference("Group") }
                                }
                            } }
                        }
                    } },
                    "other_groups": { "type": "array", "items": Self::reference("Group") }
                }
            }));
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
                    "res_model": text_or_false, "res_id": { "oneOf": [{ "type": "integer" }, { "const": false }] },
                    "type": { "type": "string", "enum": ["binary", "url"] }
                }
            }));
        schemas.insert("Attachments".to_owned(), json!({
                "type": "object", "required": ["attachments"],
                "properties": { "attachments": { "type": "array", "items": Self::reference("Attachment") } }
            }));
        schemas.insert("StoredContent".to_owned(), json!({
                "type": "object", "required": ["checksum", "name", "mimetype", "file_size"],
                "properties": { "checksum": { "type": "string", "description": "SHA-256, to write on a binary or image field" }, "name": { "type": "string" }, "mimetype": { "type": "string" }, "file_size": { "type": "integer" } }
            }));
        schemas.insert("Report".to_owned(), json!({
                "type": "object", "required": ["id", "xml_id", "name", "report_name", "report_type", "multi"],
                "properties": {
                    "id": { "type": "integer" }, "xml_id": text_or_false, "name": { "type": "string" },
                    "report_name": { "type": "string" }, "report_type": { "type": "string", "example": "qweb-pdf" }, "multi": { "type": "boolean" }
                }
            }));
        schemas.insert("PrintJob".to_owned(), json!({ "type": "object", "required": ["job_id"], "properties": { "job_id": { "type": "integer" } } }));
        schemas.insert("PrintJobState".to_owned(), json!({
                "type": "object", "required": ["state", "error", "ready"],
                "properties": { "state": { "type": "string", "enum": ["pending", "running", "done", "failed", "cancelled"] }, "error": text_or_false, "ready": { "type": "boolean" } }
            }));
        Json::Object(schemas)
    }
}
