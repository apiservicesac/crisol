use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use crisol_core::{FieldDefinition, ModelDefinition, ModelExtension, ModuleManifest};
use crisol_loader::{ModuleInstaller, TranslationCatalog};
use crisol_module_base::BaseModule;
use crisol_orm::{
    DiskAttachmentStore, Environment, Module, ModuleDataFile, RegistryBuilder, RegistryHandle,
};
use crisol_security::{AttemptLimiter, Authenticator, PermissionEngine};
use crisol_server::{CrisolServer, FieldLabelCache, RequestStatistics, ServerState};
use crisol_testkit::{DatabaseTemplate, TestDatabase};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

struct NotesSettingModule;

impl Module for NotesSettingModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("notes_setting", "1.0.0", "Notes setting").depends(&["base"])
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry.extend(
            ModelExtension::new("res.config.settings")
                .field(FieldDefinition::boolean("module_notes").string("Notes")),
        );
    }
}

struct NotesModule;

impl Module for NotesModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new("notes", "1.0.0", "Notes").depends(&["base"])
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        registry
            .model(ModelDefinition::new("note.note", "Note").field(FieldDefinition::char("name")));
    }

    fn data_files(&self) -> Vec<ModuleDataFile> {
        vec![ModuleDataFile::new(
            "data/notes.xml",
            r#"<crisol>
                <record id="grant_note_user" model="crisol.grant">
                    <field name="name">Notes</field>
                    <field name="model">note.note</field>
                    <field name="group_id" ref="base.group_user"/>
                    <field name="operations">read,write,create,unlink</field>
                </record>
                <record id="note_welcome" model="note.note"><field name="name">Welcome</field></record>
            </crisol>"#,
        )]
    }
}

async fn request(
    router: &Router,
    path: &str,
    cookie: Option<&str>,
    body: Value,
) -> (StatusCode, Value, Option<String>) {
    let method = if body.is_null() { "GET" } else { "POST" };
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(cookie) = cookie {
        builder = builder.header(header::COOKIE, cookie);
    }
    let body = if body.is_null() {
        Body::empty()
    } else {
        Body::from(body.to_string())
    };
    let response = router
        .clone()
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let cookie = response
        .headers()
        .get(header::SET_COOKIE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .map(str::to_owned);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        cookie,
    )
}

async fn save_notes_setting(router: &Router, cookie: &str, on: bool) {
    let (status, current, _) = request(
        router,
        "/api/v1/models/res.config.settings/call/default_get",
        Some(cookie),
        json!({ "ids": [], "arguments": {} }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{current}");
    let mut values = current["result"].clone();
    values["module_notes"] = json!(on);
    let (status, created, _) = request(
        router,
        "/api/v1/models/res.config.settings/create",
        Some(cookie),
        json!({ "values": values }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    let (status, action, _) = request(
        router,
        "/api/v1/models/res.config.settings/call/execute",
        Some(cookie),
        json!({ "ids": [created["id"]], "arguments": {} }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{action}");
    assert_eq!(action["result"]["tag"], "reload");
}

#[tokio::test]
async fn settings_install_and_uninstall_modules_while_the_server_runs() {
    let shared: Vec<Arc<dyn Module>> = vec![
        Arc::new(BaseModule),
        Arc::new(NotesSettingModule),
        Arc::new(NotesModule),
    ];
    let modules: Vec<&dyn Module> = shared.iter().map(|module| module.as_ref()).collect();
    let template =
        DatabaseTemplate::prepare("server_notes_setting", async |pool: &sqlx::PgPool| {
            let registry = TestDatabase::registry_of(&modules, &["notes_setting"]);
            let mut environment = Environment::begin(registry, pool).await.unwrap();
            ModuleInstaller::install(&mut environment, &modules)
                .await
                .unwrap();
            Authenticator::set_password(&mut environment, "admin", "admin-password")
                .await
                .unwrap();
            environment.commit().await.unwrap();
        })
        .await;
    let database = TestDatabase::from_template(
        &template,
        "api_module_settings",
        &modules,
        &["notes_setting"],
    )
    .await;
    let state = ServerState {
        registry: RegistryHandle::new(database.registry.clone()),
        modules: Arc::new(shared.clone()),
        pool: database.pool.clone(),
        translations: Arc::new(TranslationCatalog::from_modules(&modules).unwrap()),
        permissions: PermissionEngine::new(),
        secure_cookie: false,
        attachment_store: Arc::new(DiskAttachmentStore::new(
            std::env::temp_dir().join(format!("crisol_{}", database.name())),
        )),
        pdf_engine: None,
        max_upload_bytes: 1024 * 1024,
        attempts: Arc::new(AttemptLimiter::new()),
        trusted_proxies: Arc::new(Vec::new()),
        statistics: Arc::new(RequestStatistics::default()),
        field_labels: Arc::new(FieldLabelCache::default()),
    };
    let router = CrisolServer::router(state, None);
    let (_, _, cookie) = request(
        &router,
        "/api/v1/session/login",
        None,
        json!({ "login": "admin", "password": "admin-password" }),
    )
    .await;
    let cookie = cookie.expect("session cookie");

    let (status, _, _) = request(
        &router,
        "/api/v1/models/note.note/fields",
        Some(&cookie),
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "not installed yet");
    let (_, plan, _) = request(
        &router,
        "/api/v1/models/res.config.settings/call/module_changes",
        Some(&cookie),
        json!({ "ids": [], "arguments": { "install": ["notes"], "uninstall": [] } }),
    )
    .await;
    assert_eq!(
        plan["result"]["install"],
        json!([{ "name": "notes", "summary": "Notes" }])
    );

    save_notes_setting(&router, &cookie, true).await;
    let (status, notes, _) = request(
        &router,
        "/api/v1/models/note.note/search_read",
        Some(&cookie),
        json!({ "domain": [], "fields": ["name"] }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{notes}");
    assert_eq!(notes["records"][0]["name"], "Welcome");
    let (_, current, _) = request(
        &router,
        "/api/v1/models/res.config.settings/call/default_get",
        Some(&cookie),
        json!({ "ids": [], "arguments": {} }),
    )
    .await;
    assert_eq!(current["result"]["module_notes"], json!(true));
    let (status, created, _) = request(
        &router,
        "/api/v1/models/res.config.settings/create",
        Some(&cookie),
        json!({ "values": {}, "fields": ["module_notes"] }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    assert_eq!(
        created["record"]["module_notes"],
        json!(true),
        "a new settings record starts from the current settings"
    );

    save_notes_setting(&router, &cookie, false).await;
    let (status, _, _) = request(
        &router,
        "/api/v1/models/note.note/fields",
        Some(&cookie),
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "uninstalled");
    let (_, modules, _) = request(
        &router,
        "/api/v1/models/ir.module.module/search_read",
        Some(&cookie),
        json!({ "domain": [["name", "=", "notes"]], "fields": ["state"] }),
    )
    .await;
    assert_eq!(modules["records"][0]["state"], "uninstalled");
}
