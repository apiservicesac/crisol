use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use crisol_core::{Domain, DomainOperator, FieldValues};
use crisol_loader::{
    ExternalIdentifier, ExternalIdentifierStore, LanguageInstaller, ModuleInstaller,
    TranslationCatalog, TranslationOverwrite,
};
use crisol_module_base::BaseModule;
use crisol_orm::{DiskAttachmentStore, Environment, Module, RegistryHandle, SearchOptions};
use crisol_security::{AttemptLimiter, Authenticator, PermissionEngine};
use crisol_server::{CrisolServer, FieldLabelCache, RequestStatistics, ServerState};
use crisol_testkit::{DatabaseTemplate, TestDatabase};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

use super::ApiTestClient;

pub(crate) struct TestServer {
    pub(crate) client: ApiTestClient,
    pub(crate) router: Router,
    pub(crate) database: TestDatabase,
    pub(crate) statistics: Arc<RequestStatistics>,
}

impl TestServer {
    /// `base` installed, Spanish (Peru) active and the administrator's
    /// password set, in Spanish.
    const TEMPLATE: &'static str = "server_api";
    /// The reverse proxy the server believes.
    const PROXY: &'static str = "127.0.0.1/32";

    pub(crate) async fn start(name: &str) -> Self {
        let modules: Vec<&dyn Module> = vec![&BaseModule];
        let template = DatabaseTemplate::prepare(Self::TEMPLATE, async |pool: &sqlx::PgPool| {
            let registry = TestDatabase::registry_of(&modules, &[BaseModule::NAME]);
            let translations = TranslationCatalog::from_modules(&modules).unwrap();
            let mut environment = Environment::begin(registry, pool).await.unwrap();
            ModuleInstaller::install(&mut environment, &modules)
                .await
                .unwrap();
            LanguageInstaller::install(
                &mut environment,
                &translations,
                &["es_PE".to_owned()],
                TranslationOverwrite::UpdatableRecords,
            )
            .await
            .unwrap();
            Authenticator::set_password(&mut environment, "admin", "admin-password")
                .await
                .unwrap();
            let admin_domain = Domain::condition("login", DomainOperator::Equal, json!("admin"));
            let admin = environment
                .search("res.users", &admin_domain, &SearchOptions::new())
                .await
                .unwrap();
            admin
                .write(&mut environment, FieldValues::new().with("lang", "es_PE"))
                .await
                .unwrap();
            environment.commit().await.unwrap();
        })
        .await;
        let database =
            TestDatabase::from_template(&template, name, &modules, &[BaseModule::NAME]).await;
        let translations = Arc::new(TranslationCatalog::from_modules(&modules).unwrap());
        let state = ServerState {
            registry: RegistryHandle::new(database.registry.clone()),
            modules: Arc::new(vec![Arc::new(BaseModule)]),
            pool: database.pool.clone(),
            translations,
            permissions: PermissionEngine::new(),
            secure_cookie: false,
            attachment_store: Arc::new(DiskAttachmentStore::new(
                std::env::temp_dir().join(format!("crisol_{}", database.name())),
            )),
            pdf_engine: None,
            max_upload_bytes: 1024 * 1024,
            attempts: Arc::new(AttemptLimiter::new()),
            trusted_proxies: Arc::new(vec![TestServer::PROXY.parse().unwrap()]),
            statistics: Arc::new(RequestStatistics::default()),
            field_labels: Arc::new(FieldLabelCache::default()),
        };
        let state_statistics = state.statistics.clone();
        let router = CrisolServer::router(state, None);
        Self {
            statistics: state_statistics,
            client: ApiTestClient::new(router.clone()),
            router,
            database,
        }
    }

    /// Sets a user's password directly in the database.
    pub(crate) async fn set_password(&self, login: &str, password: &str) {
        let mut environment = self.database.environment().await;
        Authenticator::set_password(&mut environment, login, password)
            .await
            .unwrap();
        environment.commit().await.unwrap();
    }

    /// A route with its parameters unnamed (`/models/{}/read`), to compare
    /// the router with the OpenAPI document.
    pub(crate) fn route_shape(path: &str) -> String {
        let mut shape = String::new();
        let mut in_parameter = false;
        for character in path.chars() {
            match character {
                '{' => {
                    in_parameter = true;
                    shape.push('{');
                }
                '}' => {
                    in_parameter = false;
                    shape.push('}');
                }
                _ if in_parameter => {}
                other => shape.push(other),
            }
        }
        shape
    }

    /// The id of a record by external identifier (`base.group_user`).
    pub(crate) async fn reference(&self, xml_id: &str) -> i64 {
        let mut environment = self.database.environment().await;
        let identifier = ExternalIdentifier::parse(xml_id, "base").unwrap();
        ExternalIdentifierStore::record_id(&mut environment, &identifier)
            .await
            .unwrap()
    }

    /// The menu names of a user, as the web client gets them in developer
    /// mode (`X-Crisol-Debug: 1`) or not.
    pub(crate) async fn menu_names(&self, cookie: &str, developer_mode: bool) -> Vec<String> {
        let mut request = Request::builder()
            .method("GET")
            .uri("/api/v1/menus")
            .header(header::COOKIE, cookie);
        if developer_mode {
            request = request.header("x-crisol-debug", "1");
        }
        let response = self
            .router
            .clone()
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let menus: Value = serde_json::from_slice(&bytes).unwrap();
        let mut names = Vec::new();
        Self::collect_names(&menus, &mut names);
        names
    }

    /// The names of the fields a view shows a user, in developer mode or not.
    pub(crate) async fn view_field_names(
        &self,
        cookie: &str,
        model: &str,
        view_type: &str,
        developer_mode: bool,
    ) -> Vec<String> {
        let mut request = Request::builder()
            .method("GET")
            .uri(format!("/api/v1/models/{model}/views/{view_type}"))
            .header(header::COOKIE, cookie);
        if developer_mode {
            request = request.header("x-crisol-debug", "1");
        }
        let response = self
            .router
            .clone()
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let view: Value = serde_json::from_slice(&bytes).unwrap();
        let mut names = Vec::new();
        Self::collect_field_names(&view["arch"], &mut names);
        names
    }

    pub(crate) fn collect_field_names(node: &Value, names: &mut Vec<String>) {
        if node["tag"] == "field" {
            names.push(
                node["attrs"]["name"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
            );
        }
        for child in node["children"].as_array().into_iter().flatten() {
            Self::collect_field_names(child, names);
        }
    }

    pub(crate) fn collect_names(menus: &Value, names: &mut Vec<String>) {
        for menu in menus.as_array().unwrap() {
            names.push(menu["name"].as_str().unwrap().to_owned());
            Self::collect_names(&menu["children"], names);
        }
    }

    pub(crate) async fn country(&self, cookie: &str, code: &str) -> i64 {
        let (_, found, _) = self
            .call(
                "POST",
                "/api/v1/models/res.country/search_read",
                Some(cookie),
                json!({ "domain": [["code", "=", code]], "fields": ["name"] }),
            )
            .await;
        found["records"][0]["id"]
            .as_i64()
            .expect("country by ISO code")
    }

    pub(crate) async fn call(
        &self,
        method: &str,
        path: &str,
        cookie: Option<&str>,
        body: Value,
    ) -> (StatusCode, Value, Option<String>) {
        self.client.call(method, path, cookie, body).await
    }

    pub(crate) async fn call_simulating(
        &self,
        method: &str,
        path: &str,
        cookie: &str,
        user_id: i64,
        body: Value,
    ) -> (StatusCode, Value) {
        self.client
            .call_simulating(method, path, cookie, user_id, body)
            .await
    }

    pub(crate) async fn login(&self, login: &str, password: &str) -> String {
        self.client.login(login, password).await
    }
}
