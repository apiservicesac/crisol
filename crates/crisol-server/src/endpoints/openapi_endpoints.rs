use axum::Json;
use axum::extract::State;
use serde_json::{Value as JsonValue, json};

use super::ImageEndpoints;
use crate::ServerState;

/// `GET /api/openapi.json`: the generic API, with the installed models listed.
pub(crate) struct OpenApiEndpoints;

impl OpenApiEndpoints {
    pub(crate) async fn document(State(state): State<ServerState>) -> Json<JsonValue> {
        let registry = state.registry.current();
        let models: Vec<&str> = registry
            .models()
            .map(|schema| schema.name.as_str())
            .collect();
        let model_parameter = json!({ "name": "model", "in": "path", "required": true, "schema": { "type": "string", "enum": models } });
        let record_operation = |summary: &str| {
            json!({ "post": {
                "summary": summary,
                "parameters": [model_parameter.clone()],
                "requestBody": { "required": true, "content": { "application/json": { "schema": { "type": "object" } } } },
                "responses": { "200": { "description": "OK" }, "403": { "description": "Access denied" }, "422": { "description": "Validation error" } }
            }})
        };
        let mut paths = serde_json::Map::new();
        paths.insert("/api/v1/session/login".into(), json!({ "post": { "summary": "Log in and receive the session cookie", "responses": { "200": { "description": "Session, or {\"mfa\": kind} when a second factor is due" }, "401": { "description": "Wrong credentials" } } } }));
        paths.insert("/api/v1/session/mfa".into(), json!({ "post": { "summary": "Give the second factor of a pending login (code, remember this browser)", "responses": { "200": { "description": "Session" }, "401": { "description": "No pending login" }, "422": { "description": "Wrong code" } } } }));
        paths.insert("/api/v1/session/mfa/resend".into(), json!({ "post": { "summary": "Send the second factor's email again", "responses": { "204": { "description": "Sent" }, "401": { "description": "No pending login" } } } }));
        paths.insert("/api/v1/session/logout".into(), json!({ "post": { "summary": "Log out", "responses": { "204": { "description": "Logged out" } } } }));
        paths.insert("/api/v1/session".into(), json!({ "get": { "summary": "Current session", "responses": { "200": { "description": "Session" } } } }));
        let developer_mode_parameter = json!({ "name": "X-Crisol-Debug", "in": "header", "required": false, "description": "1 in developer mode: menus and view elements of Technical Features (base.group_no_one) show to internal users", "schema": { "type": "string", "enum": ["1"] } });
        paths.insert("/api/v1/menus".into(), json!({ "get": { "summary": "Menu tree", "parameters": [developer_mode_parameter.clone()], "responses": { "200": { "description": "Menus" } } } }));
        paths.insert("/api/v1/actions".into(), json!({ "get": { "summary": "Window actions the user may open", "responses": { "200": { "description": "Actions" } } } }));
        paths.insert("/api/v1/models/{model}/fields".into(), json!({ "get": { "summary": "Field metadata", "parameters": [model_parameter.clone()], "responses": { "200": { "description": "Fields" } } } }));
        paths.insert("/api/v1/models/{model}/views/{type}".into(), json!({ "get": { "summary": "Resolved view", "parameters": [model_parameter.clone(), { "name": "type", "in": "path", "required": true, "schema": { "type": "string", "enum": ["list", "form", "kanban", "search"] } }], "responses": { "200": { "description": "View" } } } }));
        for (path, summary) in [
            ("search_read", "Search and read records"),
            ("read", "Read records by id"),
            ("create", "Create a record"),
            ("write", "Update records"),
            ("unlink", "Delete records"),
            (
                "onchange",
                "Values the computed fields of a form take when one of its fields changes",
            ),
            ("name_search", "Search records by name"),
            ("read_group", "Group records with counts and sums"),
            ("history", "Audit trail of one record"),
            (
                "export",
                "Read records to export (needs the export operation)",
            ),
            (
                "import",
                "Create records from imported rows (needs the import operation)",
            ),
        ] {
            paths.insert(
                format!("/api/v1/models/{{model}}/{path}"),
                record_operation(summary),
            );
        }
        paths.insert(
            "/api/v1/models/{model}/call/{method}".into(),
            record_operation("Call an exposed model method"),
        );
        paths.insert("/api/v1/permissions/operations/{model}".into(), json!({ "get": { "summary": "Standard and named operations of a model", "parameters": [model_parameter.clone()], "responses": { "200": { "description": "Operations" } } } }));
        paths.insert("/api/v1/permissions/explain".into(), json!({ "post": { "summary": "Why a user may or may not do an operation on a model or record", "requestBody": { "required": true, "content": { "application/json": { "schema": { "type": "object", "required": ["user_id", "model", "operation"], "properties": { "user_id": { "type": "integer" }, "model": { "type": "string" }, "operation": { "type": "string" }, "record_id": { "type": "integer" } } } } } }, "responses": { "200": { "description": "Explanation" }, "403": { "description": "Only readers of permissions" } } } }));
        paths.insert("/api/v1/permissions/simulate".into(), json!({ "post": { "summary": "What a user may do on each model", "requestBody": { "required": true, "content": { "application/json": { "schema": { "type": "object", "required": ["user_id"], "properties": { "user_id": { "type": "integer" }, "models": { "type": "array", "items": { "type": "string" } } } } } } }, "responses": { "200": { "description": "Summary" } } } }));
        paths.insert("/api/v1/permissions/grants/{id}/review".into(), json!({ "get": { "summary": "SQL of a permission and whether its plan reads the whole table", "parameters": [{ "name": "id", "in": "path", "required": true, "schema": { "type": "integer" } }], "responses": { "200": { "description": "Review" } } } }));
        paths.insert("/api/v1/permissions/privileges".into(), json!({ "get": { "summary": "Applications, privileges and groups of the user form", "responses": { "200": { "description": "Privileges" } } } }));
        let upload_body = |description: &str| {
            json!({ "required": true, "content": { "multipart/form-data": { "schema": {
                "type": "object",
                "description": description,
                "properties": {
                    "file": { "type": "array", "items": { "type": "string", "format": "binary" } },
                    "res_model": { "type": "string" },
                    "res_id": { "type": "integer" },
                    "description": { "type": "string" }
                },
                "required": ["file"]
            } } } })
        };
        let content_parameters = json!([
            { "name": "download", "in": "query", "schema": { "type": "boolean" }, "description": "Content-Disposition: attachment" },
            { "name": "unique", "in": "query", "schema": { "type": "string" }, "description": "Changes with the content: cached for a year" }
        ]);
        let file_responses = json!({
            "200": { "description": "The content, with ETag" },
            "304": { "description": "Not modified (If-None-Match)" },
            "403": { "description": "Access denied" },
            "404": { "description": "No such record or content" }
        });
        paths.insert("/api/v1/attachments".into(), json!({ "post": {
            "summary": "Upload files as attachments, of a record (res_model, res_id) or on their own",
            "requestBody": upload_body("One `file` part per attachment"),
            "responses": { "200": { "description": "The attachments created" }, "403": { "description": "Access denied" }, "413": { "description": "File too large" } }
        }}));
        paths.insert("/api/v1/attachments/{id}/content".into(), json!({ "get": {
            "summary": "Download an attachment (public ones and access_token links work without a session)",
            "parameters": [
                { "name": "id", "in": "path", "required": true, "schema": { "type": "integer" } },
                content_parameters[0].clone(), content_parameters[1].clone(),
                { "name": "access_token", "in": "query", "schema": { "type": "string" } }
            ],
            "responses": file_responses.clone()
        }}));
        paths.insert("/api/v1/content".into(), json!({ "post": {
            "summary": "Store one file and get its checksum, to write on a binary or image field",
            "requestBody": upload_body("Exactly one `file` part"),
            "responses": { "200": { "description": "checksum, name, mimetype, file_size" }, "413": { "description": "File too large" } }
        }}));
        let field_parameters = |extra: JsonValue| {
            let mut parameters = vec![
                model_parameter.clone(),
                json!({ "name": "id", "in": "path", "required": true, "schema": { "type": "integer" } }),
                json!({ "name": "field", "in": "path", "required": true, "schema": { "type": "string" } }),
                content_parameters[0].clone(),
                content_parameters[1].clone(),
            ];
            if !extra.is_null() {
                parameters.push(extra);
            }
            JsonValue::Array(parameters)
        };
        paths.insert("/api/v1/content/{model}/{id}/{field}".into(), json!({ "get": {
            "summary": "Download the content of a binary or image field",
            "parameters": field_parameters(json!({ "name": "filename_field", "in": "query", "schema": { "type": "string" } })),
            "responses": file_responses.clone()
        }}));
        paths.insert(
            "/api/v1/image/{model}/{id}/{field}".into(),
            json!({ "get": {
                "summary": "An image field; a generated avatar when empty",
                "parameters": field_parameters(JsonValue::Null),
                "responses": file_responses.clone()
            }}),
        );
        let mut sized_parameters = field_parameters(JsonValue::Null);
        if let JsonValue::Array(parameters) = &mut sized_parameters {
            parameters.push(json!({ "name": "size", "in": "path", "required": true, "schema": { "type": "integer", "enum": ImageEndpoints::SIZES } }));
        }
        paths.insert(
            "/api/v1/image/{model}/{id}/{field}/{size}".into(),
            json!({ "get": {
                "summary": "An image field at 128, 256, 512, 1024 or 1920 pixels",
                "parameters": sized_parameters,
                "responses": file_responses
            }}),
        );
        let ids_parameter = json!({ "name": "ids", "in": "query", "required": true, "schema": { "type": "string" }, "description": "Record ids, comma separated: 1,2,3" });
        paths.insert("/api/v1/reports".into(), json!({ "get": {
            "summary": "The reports of a model's Print menu the user may print, for some records",
            "parameters": [
                { "name": "model", "in": "query", "required": true, "schema": { "type": "string" } },
                { "name": "ids", "in": "query", "schema": { "type": "string" } }
            ],
            "responses": { "200": { "description": "[{id, xml_id, name, report_name, report_type, multi}]" } }
        }}));
        paths.insert("/api/v1/report/{converter}/{report}".into(), json!({ "get": {
            "summary": "Print records with a report (external identifier or report_name) as pdf or html",
            "parameters": [
                { "name": "converter", "in": "path", "required": true, "schema": { "type": "string", "enum": ["pdf", "html"] } },
                { "name": "report", "in": "path", "required": true, "schema": { "type": "string" } },
                ids_parameter,
                { "name": "download", "in": "query", "schema": { "type": "boolean" } }
            ],
            "responses": {
                "200": { "description": "The file" },
                "202": { "description": "{job_id}: a job prints the records" },
                "403": { "description": "Access denied" },
                "422": { "description": "No PDF engine, or the template failed" }
            }
        }}));
        let job_parameter = json!([{ "name": "id", "in": "path", "required": true, "schema": { "type": "integer" } }]);
        paths.insert("/api/v1/report/jobs/{id}".into(), json!({ "get": {
            "summary": "The state of a print job of the user: {state, error, ready}",
            "parameters": job_parameter.clone(),
            "responses": { "200": { "description": "The job" }, "404": { "description": "No such job of the user" } }
        }}));
        paths.insert("/api/v1/report/jobs/{id}/content".into(), json!({ "get": {
            "summary": "The file a print job made",
            "parameters": job_parameter,
            "responses": { "200": { "description": "The file" }, "404": { "description": "Not ready, or no such job of the user" } }
        }}));
        Json(json!({
            "openapi": "3.1.0",
            "info": { "title": "Crisol API", "version": env!("CARGO_PKG_VERSION") },
            "paths": paths,
        }))
    }
}
