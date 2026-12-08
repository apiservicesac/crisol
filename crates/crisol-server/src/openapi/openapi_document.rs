use crisol_orm::{ModuleRoute, Registry, RouteAccess, RouteAnswer, RouteMethod};
use serde_json::{Map, Value as Json, json};

use super::{OpenApiOperation, OpenApiSchemas};
use crate::endpoints::ImageEndpoints;

/// `GET /api/openapi.json`: every endpoint of the API (`docs/03-api.md`)
/// and the routes of the installed modules, with their request and answer
/// schemas, the installed models listed where a path names one.
pub struct OpenApiDocument;

impl OpenApiDocument {
    /// The document for the modules of `registry`.
    pub fn of(registry: &Registry) -> Json {
        let mut paths = Map::new();
        Self::session_paths(&mut paths);
        Self::metadata_paths(&mut paths, registry);
        Self::record_paths(&mut paths, registry);
        Self::permission_paths(&mut paths, registry);
        Self::content_paths(&mut paths, registry);
        Self::report_paths(&mut paths);
        for route in registry.routes() {
            Self::insert(
                &mut paths,
                &format!("/api/v1{}", route.path()),
                Self::method_name(route.method()),
                Self::route_operation(route.as_ref()),
            );
        }
        json!({
            "openapi": "3.1.0",
            "info": {
                "title": "Crisol API",
                "version": env!("CARGO_PKG_VERSION"),
                "description": "JSON over HTTP (docs/03-api.md). Every answer that fails carries {\"error\": {\"code\", \"message\"}}. Changes (every method but GET, and the report GETs) must come from the web client's origin or from a program that sends neither Origin nor Sec-Fetch-Site."
            },
            "security": [{ OpenApiSchemas::SESSION: [] }, { OpenApiSchemas::API_KEY: [] }],
            "paths": paths,
            "components": OpenApiSchemas::components(),
        })
    }

    fn insert(
        paths: &mut Map<String, Json>,
        path: &str,
        method: &str,
        operation: OpenApiOperation,
    ) {
        let entry = paths.entry(path.to_owned()).or_insert_with(|| json!({}));
        entry[method] = operation.into_json();
    }

    fn method_name(method: RouteMethod) -> &'static str {
        match method {
            RouteMethod::Get => "get",
            RouteMethod::Post => "post",
        }
    }

    fn model_parameter(registry: &Registry) -> Json {
        let models: Vec<&str> = registry
            .models()
            .map(|schema| schema.name.as_str())
            .collect();
        json!({ "name": "model", "in": "path", "required": true, "schema": { "type": "string", "enum": models } })
    }

    fn id_schema() -> Json {
        json!({ "type": "integer" })
    }

    fn session_paths(paths: &mut Map<String, Json>) {
        Self::insert(
            paths,
            "/api/v1/session/login",
            "post",
            OpenApiOperation::new("Log in and receive the session cookie")
                .public()
                .body("LoginRequest")
                .answer(
                    "The session, or the second factor still due (a pending session cookie)",
                    "SessionAnswer",
                )
                .refusing(&[400, 401, 403, 429]),
        );
        Self::insert(
            paths,
            "/api/v1/session/logout",
            "post",
            OpenApiOperation::new("Log out")
                .answer_empty(204, "Logged out, the cookie cleared")
                .refusing(&[403]),
        );
        Self::insert(
            paths,
            "/api/v1/session",
            "get",
            OpenApiOperation::new("The current session").answer("The session", "SessionInfo"),
        );
    }

    fn metadata_paths(paths: &mut Map<String, Json>, registry: &Registry) {
        let developer_mode = json!({ "name": "X-Crisol-Debug", "in": "header", "required": false, "description": "1 in developer mode: menus and view elements of Technical Features (base.group_no_one) show to internal users", "schema": { "type": "string", "enum": ["1"] } });
        Self::insert(
            paths,
            "/api/v1/menus",
            "get",
            OpenApiOperation::new("The menu tree the user may see")
                .parameter(developer_mode.clone())
                .answer_schema(
                    200,
                    "Root menus (apps) with their children",
                    json!({ "type": "array", "items": OpenApiSchemas::reference("Menu") }),
                ),
        );
        Self::insert(
            paths,
            "/api/v1/actions",
            "get",
            OpenApiOperation::new("Window actions the user may open").answer_schema(
                200,
                "The actions, by id",
                json!({ "type": "array", "items": OpenApiSchemas::reference("WindowAction") }),
            ),
        );
        Self::insert(
            paths,
            "/api/v1/models/{model}/fields",
            "get",
            OpenApiOperation::new("The fields the user may read, by name")
                .parameter(Self::model_parameter(registry))
                .answer("Field metadata in the user's language", "Fields")
                .refusing(&[403, 404]),
        );
        Self::insert(
            paths,
            "/api/v1/models/{model}/views/{type}",
            "get",
            OpenApiOperation::new("A view with every extension applied, translated")
                .parameter(Self::model_parameter(registry))
                .path(
                    "type",
                    json!({ "type": "string", "enum": ["list", "form", "kanban", "search"] }),
                )
                .query(
                    "view",
                    false,
                    json!({ "type": "string" }),
                    "External identifier of the view an action names, instead of the primary one",
                )
                .parameter(developer_mode)
                .answer("The view as a JSON tree", "View")
                .refusing(&[403, 404]),
        );
    }

    fn record_paths(paths: &mut Map<String, Json>, registry: &Registry) {
        for (operation, summary, request, answer) in [
            (
                "search_read",
                "Search and read records",
                "SearchReadRequest",
                "SearchReadAnswer",
            ),
            ("read", "Read records by id", "ReadRequest", "Records"),
            ("create", "Create a record", "CreateRequest", "CreateAnswer"),
            ("write", "Update records", "WriteRequest", "Done"),
            ("unlink", "Delete records", "IdsRequest", "Done"),
            (
                "onchange",
                "What changing a field of a form changes, nothing written",
                "OnchangeRequest",
                "OnchangeAnswer",
            ),
            (
                "name_search",
                "Search records by name (many2one inputs)",
                "NameSearchRequest",
                "NameSearchAnswer",
            ),
            (
                "read_group",
                "Group records with counts and sums",
                "ReadGroupRequest",
                "ReadGroupAnswer",
            ),
            (
                "export",
                "Read records to export (the export operation)",
                "ExportRequest",
                "Records",
            ),
            (
                "import",
                "Create records from imported rows (the import and create operations)",
                "ImportRequest",
                "ImportAnswer",
            ),
        ] {
            Self::insert(
                paths,
                &format!("/api/v1/models/{{model}}/{operation}"),
                "post",
                OpenApiOperation::new(summary)
                    .parameter(Self::model_parameter(registry))
                    .body(request)
                    .answer("OK", answer)
                    .refusing(&[400, 403, 404, 422]),
            );
        }
        Self::insert(
            paths,
            "/api/v1/models/{model}/call/{method}",
            "post",
            OpenApiOperation::new("Call a method exposed with #[api(read)] or #[api(write)]")
                .parameter(Self::model_parameter(registry))
                .path("method", json!({ "type": "string" }))
                .body("CallRequest")
                .answer("What the method answers", "CallAnswer")
                .refusing(&[400, 403, 404, 422]),
        );
    }

    fn permission_paths(paths: &mut Map<String, Json>, registry: &Registry) {
        Self::insert(
            paths,
            "/api/v1/permissions/operations/{model}",
            "get",
            OpenApiOperation::new("Standard and named operations of a model")
                .parameter(Self::model_parameter(registry))
                .answer_schema(
                    200,
                    "The operations",
                    json!({ "type": "array", "items": OpenApiSchemas::reference("Operation") }),
                )
                .refusing(&[403, 404]),
        );
        Self::insert(
            paths,
            "/api/v1/permissions/explain",
            "post",
            OpenApiOperation::new("Why a user may or may not do an operation on a model or record (readers of crisol.grant)")
                .body("ExplainRequest")
                .answer("The decision and the grants behind it", "Explanation")
                .refusing(&[400, 403, 404]),
        );
        Self::insert(
            paths,
            "/api/v1/permissions/simulate",
            "post",
            OpenApiOperation::new("What a user may do on each model (readers of crisol.grant)")
                .body("SimulateRequest")
                .answer("The operations per model", "Simulation")
                .refusing(&[400, 403, 404]),
        );
        Self::insert(
            paths,
            "/api/v1/permissions/grants/{id}/review",
            "get",
            OpenApiOperation::new(
                "The SQL of a permission and whether its plan reads the whole table",
            )
            .path("id", Self::id_schema())
            .answer("The review", "GrantReview")
            .refusing(&[403, 404]),
        );
        Self::insert(
            paths,
            "/api/v1/permissions/privileges",
            "get",
            OpenApiOperation::new("Applications, privileges and groups of the user form")
                .answer("The privileges", "Privileges"),
        );
    }

    fn content_paths(paths: &mut Map<String, Json>, registry: &Registry) {
        let download = json!({ "type": "boolean" });
        let file = |operation: OpenApiOperation| {
            operation
                .query(
                    "download",
                    false,
                    download.clone(),
                    "Content-Disposition: attachment",
                )
                .query(
                    "unique",
                    false,
                    json!({ "type": "string" }),
                    "Changes with the content: cached for a year",
                )
                .answer_file("The content, with its ETag")
                .answer_empty(304, "Not modified (If-None-Match)")
                .refusing(&[403, 404])
        };
        Self::insert(
            paths,
            "/api/v1/attachments",
            "post",
            OpenApiOperation::new(
                "Upload files as attachments, of a record (res_model, res_id) or on their own",
            )
            .body_schema("multipart/form-data", OpenApiSchemas::reference("Upload"))
            .answer("The attachments created", "Attachments")
            .refusing(&[400, 403, 413]),
        );
        Self::insert(
            paths,
            "/api/v1/attachments/{id}/content",
            "get",
            file(
                OpenApiOperation::new(
                    "Download an attachment (public ones and access_token links without a session)",
                )
                .session_optional()
                .path("id", Self::id_schema())
                .query(
                    "access_token",
                    false,
                    json!({ "type": "string" }),
                    "The token of a shared attachment",
                ),
            )
            .refusing(&[401]),
        );
        Self::insert(
            paths,
            "/api/v1/content",
            "post",
            OpenApiOperation::new("Store one file and get its checksum, to write on a binary or image field")
                .body_schema("multipart/form-data", json!({ "type": "object", "required": ["file"], "properties": { "file": { "type": "string", "format": "binary" } } }))
                .answer("The stored content", "StoredContent")
                .refusing(&[400, 403, 413]),
        );
        let record_field = |operation: OpenApiOperation| {
            operation
                .parameter(Self::model_parameter(registry))
                .path("id", Self::id_schema())
                .path("field", json!({ "type": "string" }))
        };
        Self::insert(
            paths,
            "/api/v1/content/{model}/{id}/{field}",
            "get",
            file(
                record_field(OpenApiOperation::new(
                    "Download the content of a binary or image field",
                ))
                .query(
                    "filename_field",
                    false,
                    json!({ "type": "string" }),
                    "The char field holding the file name",
                ),
            ),
        );
        Self::insert(
            paths,
            "/api/v1/image/{model}/{id}/{field}",
            "get",
            file(record_field(OpenApiOperation::new(
                "An image field; a generated avatar when empty",
            ))),
        );
        Self::insert(
            paths,
            "/api/v1/image/{model}/{id}/{field}/{size}",
            "get",
            file(
                record_field(OpenApiOperation::new(
                    "An image field at 128, 256, 512, 1024 or 1920 pixels",
                ))
                .path(
                    "size",
                    json!({ "type": "integer", "enum": ImageEndpoints::SIZES }),
                ),
            ),
        );
    }

    fn report_paths(paths: &mut Map<String, Json>) {
        let ids = json!({ "type": "string", "example": "1,2,3" });
        Self::insert(
            paths,
            "/api/v1/reports",
            "get",
            OpenApiOperation::new(
                "The reports of a model's Print menu the user may print, for some records",
            )
            .query(
                "model",
                true,
                json!({ "type": "string" }),
                "The model of the records",
            )
            .query(
                "ids",
                false,
                ids.clone(),
                "Record ids, comma separated: only reports whose domain they match",
            )
            .answer_schema(
                200,
                "The reports",
                json!({ "type": "array", "items": OpenApiSchemas::reference("Report") }),
            ),
        );
        Self::insert(
            paths,
            "/api/v1/report/{converter}/{report}",
            "get",
            OpenApiOperation::new(
                "Print records with a report (its external identifier or report_name)",
            )
            .path(
                "converter",
                json!({ "type": "string", "enum": ["pdf", "html"] }),
            )
            .path("report", json!({ "type": "string" }))
            .query("ids", true, ids, "Record ids, comma separated")
            .query(
                "download",
                false,
                json!({ "type": "boolean" }),
                "Content-Disposition: attachment",
            )
            .answer_file("The PDF or HTML file")
            .answer_schema(
                202,
                "More than 20 records as PDF: a job prints them",
                OpenApiSchemas::reference("PrintJob"),
            )
            .refusing(&[400, 403, 404, 422]),
        );
        Self::insert(
            paths,
            "/api/v1/report/jobs/{id}",
            "get",
            OpenApiOperation::new("The state of a print job of the user")
                .path("id", Self::id_schema())
                .answer("The job", "PrintJobState")
                .refusing(&[404]),
        );
        Self::insert(
            paths,
            "/api/v1/report/jobs/{id}/content",
            "get",
            OpenApiOperation::new("The file a print job made")
                .path("id", Self::id_schema())
                .answer_file("The file")
                .refusing(&[404]),
        );
    }

    /// A module's route from its contract: the body or query it reads, what
    /// it answers, and the refusals of the route and of the server.
    fn route_operation(route: &dyn ModuleRoute) -> OpenApiOperation {
        let contract = route.contract();
        let mut operation = OpenApiOperation::new(route.summary());
        operation = match route.access() {
            RouteAccess::Public => operation.public(),
            RouteAccess::PendingSession => operation.pending_session().refusing(&[429]),
        };
        if let Some(request) = &contract.request {
            operation = match route.method() {
                RouteMethod::Post => operation.body_schema("application/json", request.clone()),
                RouteMethod::Get => Self::query_parameters(operation, request),
            };
        }
        if route.method() == RouteMethod::Post {
            operation = operation.refusing(&[400, 403]);
        }
        if !route.attempt_limits().is_empty() {
            operation = operation.refusing(&[429]);
        }
        operation = match (&contract.answer, route.runs_after_answer()) {
            (_, true) | (RouteAnswer::NoContent, _) => operation.answer_empty(
                204,
                "Done; a route that runs after answering reports its failures to the log only",
            ),
            (RouteAnswer::Json(schema), false) => {
                operation.answer_schema(200, "OK", schema.clone())
            }
            (RouteAnswer::Session, false) => operation.answer(
                "The session, with its cookie, or the second factor still due",
                "SessionAnswer",
            ),
        };
        operation.refusing(&contract.refusals)
    }

    /// The properties of a `GET` route's request schema, as query parameters.
    fn query_parameters(mut operation: OpenApiOperation, request: &Json) -> OpenApiOperation {
        let required: Vec<&str> = request["required"]
            .as_array()
            .map(|names| names.iter().filter_map(Json::as_str).collect())
            .unwrap_or_default();
        if let Some(properties) = request["properties"].as_object() {
            for (name, schema) in properties {
                let description = schema["description"].as_str().unwrap_or_default();
                operation = operation.query(
                    name,
                    required.contains(&name.as_str()),
                    schema.clone(),
                    description,
                );
            }
        }
        operation
    }
}
