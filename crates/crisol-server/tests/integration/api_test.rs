use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode, header};
use crisol_core::{Domain, DomainOperator, FieldValues};
use crisol_loader::{
    ExternalIdentifier, ExternalIdentifierStore, LanguageInstaller, ModuleInstaller,
    TranslationCatalog, TranslationOverwrite,
};
use crisol_module_base::BaseModule;
use crisol_orm::{
    DiskAttachmentStore, Environment, Module, RegistryBuilder, RegistryHandle, SearchOptions,
};
use crisol_security::{
    ApiKeyAuthenticator, AttemptKind, AttemptLimiter, Authenticator, PermissionEngine,
};
use crisol_server::{CrisolServer, FieldLabelCache, RequestStatistics, ServerState};
use crisol_testkit::{DatabaseTemplate, TestDatabase};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

pub(crate) struct TestServer {
    router: Router,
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
        Self {
            statistics: state.statistics.clone(),
            router: CrisolServer::router(state, None),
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
    fn route_shape(path: &str) -> String {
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

    /// A call seen as another user (`X-Crisol-Simulate-User`).
    async fn call_simulating(
        &self,
        method: &str,
        path: &str,
        cookie: &str,
        user_id: i64,
        body: Value,
    ) -> (StatusCode, Value) {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::COOKIE, cookie)
            .header("x-crisol-simulate-user", user_id.to_string());
        let body = if method == "GET" {
            Body::empty()
        } else {
            Body::from(body.to_string())
        };
        let response = self
            .router
            .clone()
            .oneshot(request.body(body).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    pub(crate) async fn call(
        &self,
        method: &str,
        path: &str,
        cookie: Option<&str>,
        body: Value,
    ) -> (StatusCode, Value, Option<String>) {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(cookie) = cookie {
            request = request.header(header::COOKIE, cookie);
        }
        let body = if method == "GET" {
            Body::empty()
        } else {
            Body::from(body.to_string())
        };
        let response = self
            .router
            .clone()
            .oneshot(request.body(body).unwrap())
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
        let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, json, cookie)
    }

    /// The menu names of a user, as the web client gets them in developer
    /// mode (`X-Crisol-Debug: 1`) or not.
    async fn menu_names(&self, cookie: &str, developer_mode: bool) -> Vec<String> {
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
    async fn view_field_names(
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

    fn collect_field_names(node: &Value, names: &mut Vec<String>) {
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

    fn collect_names(menus: &Value, names: &mut Vec<String>) {
        for menu in menus.as_array().unwrap() {
            names.push(menu["name"].as_str().unwrap().to_owned());
            Self::collect_names(&menu["children"], names);
        }
    }

    async fn country(&self, cookie: &str, code: &str) -> i64 {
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

    pub(crate) async fn login(&self, login: &str, password: &str) -> String {
        let (status, _, cookie) = self
            .call(
                "POST",
                "/api/v1/session/login",
                None,
                json!({ "login": login, "password": password }),
            )
            .await;
        assert_eq!(status, StatusCode::OK);
        cookie.expect("session cookie")
    }
}

#[tokio::test]
async fn login_session_and_logout() {
    let server = TestServer::start("api_session").await;
    let (status, body, _) = server
        .call("GET", "/api/v1/session", None, json!(null))
        .await;
    assert_eq!(
        (status, body["error"]["code"].as_str()),
        (StatusCode::UNAUTHORIZED, Some("not_authenticated"))
    );
    let (status, _, _) = server
        .call(
            "POST",
            "/api/v1/session/login",
            None,
            json!({ "login": "admin", "password": "wrong-password" }),
        )
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let cookie = server.login("admin", "admin-password").await;
    let (status, body, _) = server
        .call("GET", "/api/v1/session", Some(&cookie), json!(null))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["user"]["login"], "admin");
    assert_eq!(
        body["lang_parameters"]["date_format"], "%d/%m/%Y",
        "dates follow the user's language"
    );
    assert!(
        body["groups"]
            .as_array()
            .unwrap()
            .contains(&json!("base.group_system"))
    );

    let (status, _, _) = server
        .call("POST", "/api/v1/session/logout", Some(&cookie), json!({}))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _, _) = server
        .call("GET", "/api/v1/session", Some(&cookie), json!(null))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn crud_with_audit_translations_and_hidden_secrets() {
    let server = TestServer::start("api_crud").await;
    let cookie = server.login("admin", "admin-password").await;
    let peru = server.country(&cookie, "PE").await;
    let models = "/api/v1/models";
    let (_, fields, _) = server
        .call(
            "GET",
            &format!("{models}/res.partner/fields"),
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(
        fields["city"]["string"], "Ciudad",
        "labels are ir.model.fields records translated to the user's language"
    );
    let (_, user_fields, _) = server
        .call(
            "GET",
            &format!("{models}/res.users/fields"),
            Some(&cookie),
            json!(null),
        )
        .await;
    assert!(user_fields.get("password_hash").is_none());

    let (status, created, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/create"),
            Some(&cookie),
            json!({ "values": { "name": "Acme", "country_id": peru } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    let id = created["id"].as_i64().unwrap();
    let (_, found, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/search_read"),
            Some(&cookie),
            json!({ "domain": [["name", "=", "Acme"]], "fields": ["name", "country_id"] }),
        )
        .await;
    assert_eq!(found["total"], 1);
    assert_eq!(
        found["records"][0]["country_id"],
        json!([peru, "Perú"]),
        "country names are translated records"
    );

    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/write"),
            Some(&cookie),
            json!({ "ids": [id], "values": { "city": "Lima" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (_, audit, _) = server
        .call(
            "POST",
            &format!("{models}/audit.log/search_read"),
            Some(&cookie),
            json!({ "fields": ["operation", "model"] }),
        )
        .await;
    assert_eq!(audit["total"], 2);

    let (_, users, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/read"),
            Some(&cookie),
            json!({ "ids": [1] }),
        )
        .await;
    assert!(users["records"][0].get("password_hash").is_none());
    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/write"),
            Some(&cookie),
            json!({ "ids": [1], "values": { "password_hash": "x" } }),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn internal_users_get_no_settings_and_no_writes_on_admin_models() {
    let server = TestServer::start("api_access").await;
    let admin = server.login("admin", "admin-password").await;
    let models = "/api/v1/models";
    let internal_user = server.reference("base.group_user").await;
    let partner_manager = server.reference("base.group_partner_manager").await;
    let (status, created, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/create"),
            Some(&admin),
            json!({ "values": { "name": "Ana", "login": "ana", "lang": "es_PE", "company_id": 1, "company_ids": [1], "group_ids": [internal_user, partner_manager] } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    {
        let pool = &server.database.pool;
        let registry =
            Arc::new(RegistryBuilder::build(&[&BaseModule], &["base".to_owned()]).unwrap());
        let mut environment = Environment::begin(registry, pool).await.unwrap();
        Authenticator::set_password(&mut environment, "ana", "ana-password")
            .await
            .unwrap();
        environment.commit().await.unwrap();
    }
    let ana = server.login("ana", "ana-password").await;
    let (_, menus, _) = server
        .call("GET", "/api/v1/menus", Some(&ana), json!(null))
        .await;
    let names: Vec<&str> = menus
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|menu| menu["name"].as_str())
        .collect();
    assert_eq!(names, ["Contactos"]);
    let (status, body, _) = server
        .call(
            "POST",
            &format!("{models}/res.currency/create"),
            Some(&ana),
            json!({ "values": { "name": "BTC", "symbol": "B" } }),
        )
        .await;
    assert_eq!(
        (status, body["error"]["code"].as_str()),
        (StatusCode::FORBIDDEN, Some("access_denied"))
    );
    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/create"),
            Some(&ana),
            json!({ "values": { "name": "Cliente de Ana" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn views_are_resolved_or_generated() {
    let server = TestServer::start("api_views").await;
    let cookie = server.login("admin", "admin-password").await;
    let (_, form, _) = server
        .call(
            "GET",
            "/api/v1/models/res.partner/views/form",
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(form["xml_id"], "base.view_partner_form");
    assert_eq!(form["arch"]["tag"], "form");
    assert_eq!(
        form["arch"]["attrs"]["string"], "Contactos",
        "views are translated term by term in the user's language"
    );
    let (_, generated, _) = server
        .call(
            "GET",
            "/api/v1/models/ir.sequence.date_range/views/form",
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(generated["xml_id"], Value::Null);
    assert_eq!(generated["arch"]["children"][0]["tag"], "sheet");
    let (status, _, _) = server
        .call(
            "GET",
            "/api/v1/models/res.partner/views/gantt",
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_, named, _) = server
        .call(
            "GET",
            "/api/v1/models/res.partner/views/form?view=base.view_partner_form",
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(named["xml_id"], "base.view_partner_form");
    let (status, _, _) = server
        .call(
            "GET",
            "/api/v1/models/res.partner/views/form?view=base.view_users_form",
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(
        status,
        StatusCode::NOT_FOUND,
        "a view of another model is not found"
    );
}

#[tokio::test]
async fn action_buttons_name_their_action_by_id() {
    let server = TestServer::start("api_action_buttons").await;
    let form_view = server.reference("base.view_partner_form").await;
    let companies = server.reference("base.action_companies").await;
    let mut environment =
        Environment::begin(server.database.registry.clone(), &server.database.pool)
            .await
            .unwrap();
    environment
        .create(
            "ir.ui.view",
            vec![FieldValues::new()
                .with("name", "res.partner.form.buttons")
                .with("model", "res.partner")
                .with("inherit_id", form_view)
                .with(
                    "arch_db",
                    r#"<sheet position="inside"><button name="%(base.action_companies)d" type="action" string="Companies"/><button name="%(base.no_such_action)d" type="action" string="Gone"/></sheet>"#,
                )],
        )
        .await
        .unwrap();
    environment.commit().await.unwrap();
    let cookie = server.login("admin", "admin-password").await;
    let (_, form, _) = server
        .call(
            "GET",
            "/api/v1/models/res.partner/views/form",
            Some(&cookie),
            json!(null),
        )
        .await;
    let text = form.to_string();
    assert!(text.contains(&format!(r#""name":"{companies}""#)), "{text}");
    assert!(
        !text.contains("no_such_action") && !text.contains("Gone"),
        "{text}"
    );
}

#[tokio::test]
async fn general_settings_view_extends_the_settings_form() {
    let server = TestServer::start("api_general_settings").await;
    let users = server.reference("base.action_users").await;
    let cookie = server.login("admin", "admin-password").await;
    let (status, form, _) = server
        .call(
            "GET",
            "/api/v1/models/res.config.settings/views/form",
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(form["xml_id"], "base.res_config_settings_view_form");
    assert_eq!(form["arch"]["attrs"]["js_class"], "base_settings");
    let text = form.to_string();
    assert!(text.contains(r#""name":"general_settings""#), "{text}");
    assert!(text.contains(&format!(r#""name":"{users}""#)), "{text}");
    assert!(
        !text.contains("Manage Languages") && !text.contains("Administrar idiomas"),
        "developer mode only: {text}"
    );
    let (_, actions, _) = server
        .call("GET", "/api/v1/actions", Some(&cookie), json!(null))
        .await;
    let settings = actions
        .as_array()
        .unwrap()
        .iter()
        .find(|action| action["xml_id"] == "base.action_general_configuration")
        .expect("the settings action");
    assert_eq!(settings["path"], "settings");
    assert_eq!(settings["view_modes"], json!(["form"]));
}

#[tokio::test]
async fn read_group_and_history_with_old_and_new_values() {
    let server = TestServer::start("api_group_history").await;
    let cookie = server.login("admin", "admin-password").await;
    let peru = server.country(&cookie, "PE").await;
    let united_states = server.country(&cookie, "US").await;
    let models = "/api/v1/models";
    for (name, city) in [
        ("Acme", "Lima"),
        ("Beta", "Lima"),
        ("Gamma", "Cusco"),
        ("Delta", ""),
    ] {
        let mut values = json!({ "name": name, "country_id": peru });
        if !city.is_empty() {
            values["city"] = json!(city);
        }
        server
            .call(
                "POST",
                &format!("{models}/res.partner/create"),
                Some(&cookie),
                json!({ "values": values }),
            )
            .await;
    }
    let (status, grouped, _) = server
        .call("POST", &format!("{models}/res.partner/read_group"), Some(&cookie), json!({ "domain": [["name", "in", ["Acme", "Beta", "Gamma", "Delta"]]], "groupby": "city" }))
        .await;
    assert_eq!(status, StatusCode::OK, "{grouped}");
    let labels: Vec<(&str, i64)> = grouped["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|group| {
            (
                group["label"].as_str().unwrap(),
                group["count"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(labels, [("Cusco", 1), ("Lima", 2), ("Sin valor", 1)]);
    assert_eq!(
        grouped["groups"][1]["domain"],
        json!([["city", "=", "Lima"]])
    );
    assert_eq!(grouped["totals"]["count"], 4);
    let (_, by_country, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/read_group"),
            Some(&cookie),
            json!({ "domain": [["name", "=", "Acme"]], "groupby": "country_id" }),
        )
        .await;
    assert_eq!(by_country["groups"][0]["value"], json!([peru, "Perú"]));

    let (_, found, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/search_read"),
            Some(&cookie),
            json!({ "domain": [["name", "=", "Acme"]], "fields": ["name"] }),
        )
        .await;
    let id = found["records"][0]["id"].as_i64().unwrap();
    server.call("POST", &format!("{models}/res.partner/write"), Some(&cookie), json!({ "ids": [id], "values": { "city": "Arequipa", "country_id": united_states, "is_company": true } })).await;
    server
        .call(
            "POST",
            &format!("{models}/res.partner/write"),
            Some(&cookie),
            json!({ "ids": [id], "values": { "city": "Arequipa" } }),
        )
        .await;
    let (status, history, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/history"),
            Some(&cookie),
            json!({ "id": id }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{history}");
    let entries = history["entries"].as_array().unwrap();
    assert_eq!(
        entries.len(),
        2,
        "the second write changed nothing and is not recorded: {history}"
    );
    assert_eq!(entries[0]["operation"], "write");
    assert_eq!(entries[0]["user"], json!([1, "Administrator"]));
    let changes = entries[0]["changes"].as_array().unwrap();
    let city = changes
        .iter()
        .find(|change| change["field"] == "city")
        .unwrap();
    assert_eq!(
        (
            city["label"].as_str(),
            city["old"].as_str(),
            city["new"].as_str()
        ),
        (Some("Ciudad"), Some("Lima"), Some("Arequipa"))
    );
    let country = changes
        .iter()
        .find(|change| change["field"] == "country_id")
        .unwrap();
    assert_eq!(
        (country["old"].as_str(), country["new"].as_str()),
        (Some("Perú"), Some("Estados Unidos"))
    );
    let company = changes
        .iter()
        .find(|change| change["field"] == "is_company")
        .unwrap();
    assert_eq!(
        (company["old"].as_str(), company["new"].as_str()),
        (Some("No"), Some("Sí"))
    );
    assert_eq!(entries[1]["operation"], "create");

    let (_, menus, _) = server
        .call("GET", "/api/v1/menus", Some(&cookie), json!(null))
        .await;
    assert_eq!(menus[0]["icon"], "users");
    assert_eq!(menus[0]["children"][0]["icon"], Value::Null);
}

#[tokio::test]
async fn activating_a_language_loads_the_terms_of_every_module() {
    let server = TestServer::start("api_language").await;
    let cookie = server.login("admin", "admin-password").await;
    let peru = server.country(&cookie, "PE").await;
    let models = "/api/v1/models";
    let (_, languages, _) = server
        .call(
            "POST",
            &format!("{models}/res.lang/search_read"),
            Some(&cookie),
            json!({ "domain": [["code", "=", "es_MX"], ["active", "=", false]], "fields": ["code"] }),
        )
        .await;
    let mexican = languages["records"][0]["id"]
        .as_i64()
        .expect("es_MX is inactive");
    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.lang/write"),
            Some(&cookie),
            json!({ "ids": [mexican], "values": { "active": true } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/write"),
            Some(&cookie),
            json!({ "ids": [1], "values": { "lang": "es_MX" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (_, found, _) = server
        .call(
            "POST",
            &format!("{models}/res.country/read"),
            Some(&cookie),
            json!({ "ids": [peru], "fields": ["name"] }),
        )
        .await;
    assert_eq!(found["records"][0]["name"], "Perú");
    let (_, fields, _) = server
        .call(
            "GET",
            &format!("{models}/res.currency.rate/fields"),
            Some(&cookie),
            json!(null),
        )
        .await;
    let (_, country_fields, _) = server
        .call(
            "GET",
            &format!("{models}/res.country/fields"),
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(
        (
            &country_fields["state_ids"]["relation"],
            &country_fields["state_ids"]["relation_field"]
        ),
        (&json!("res.country.state"), &json!("country_id")),
        "one2many fields name the many2one pointing back"
    );
    assert_eq!(
        country_fields["name_position"]["selection"][0],
        json!(["before", "Antes de la dirección"]),
        "selection labels are ir.model.fields.selection records"
    );
    assert_eq!(
        fields["company_id"]["help"],
        "Compañía que usa la tasa; vacío significa todas las compañías",
        "es_MX reads es.po, then es_419.po"
    );
}

#[tokio::test]
async fn actions_expose_their_path_and_external_identifier() {
    let server = TestServer::start("api_action_paths").await;
    let cookie = server.login("admin", "admin-password").await;
    let (_, menus, _) = server
        .call("GET", "/api/v1/menus", Some(&cookie), json!(null))
        .await;
    let contacts = &menus[0]["children"][0]["action"];
    assert_eq!(contacts["path"], "contacts");
    assert_eq!(contacts["xml_id"], "base.action_partners");
    assert_eq!(
        contacts["help"], "Cree un contacto en su libreta de direcciones.",
        "the help of the empty view is translated"
    );

    let (status, actions, _) = server
        .call("GET", "/api/v1/actions", Some(&cookie), json!(null))
        .await;
    assert_eq!(status, StatusCode::OK);
    let sequences = actions
        .as_array()
        .unwrap()
        .iter()
        .find(|action| action["xml_id"] == "base.action_sequences")
        .expect("sequences action");
    assert_eq!(
        (&sequences["path"], &sequences["model"]),
        (&json!("sequences"), &json!("ir.sequence"))
    );
    assert_eq!(
        (&sequences["target"], &sequences["binding_model"]),
        (&json!("current"), &json!(false)),
        "actions open in the main area unless their target is new, bound to no model"
    );

    let (status, body, _) = server
        .call(
            "POST",
            "/api/v1/models/ir.actions.act_window/create",
            Some(&cookie),
            json!({ "values": { "name": "Partners", "res_model": "res.partner", "path": "new" } }),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        body["error"]["message"], "'new' está reservado y no se puede usar como ruta.",
        "constraint messages reach the user in their language"
    );
}

#[tokio::test]
async fn permissions_explain_simulate_and_hide_fields() {
    let server = TestServer::start("api_permissions").await;
    let admin = server.login("admin", "admin-password").await;
    let (_, session, _) = server
        .call("GET", "/api/v1/session", Some(&admin), json!(null))
        .await;
    let admin_id = session["user"]["id"].as_i64().unwrap();
    let models = "/api/v1/models";
    let internal_user = server.reference("base.group_user").await;
    let (_, ana, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/create"),
            Some(&admin),
            json!({ "values": { "name": "Ana", "login": "ana", "company_id": 1, "company_ids": [1], "group_ids": [internal_user] } }),
        )
        .await;
    let ana_id = ana["id"].as_i64().unwrap();
    server.set_password("ana", "ana-password").await;
    let (status, grant, _) = server
        .call(
            "POST",
            &format!("{models}/crisol.grant/create"),
            Some(&admin),
            json!({ "values": { "name": "Ana edits contacts", "model": "res.partner", "user_id": ana_id, "operations": "write" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{grant}");
    let (status, invalid, _) = server
        .call(
            "POST",
            &format!("{models}/crisol.grant/create"),
            Some(&admin),
            json!({ "values": { "name": "Broken", "model": "res.partner", "operations": "read", "domain": "[[\"nope\", \"=\", 1]]" } }),
        )
        .await;
    assert_eq!(
        (status, invalid["error"]["code"].as_str()),
        (StatusCode::UNPROCESSABLE_ENTITY, Some("validation"))
    );
    server
        .call(
            "POST",
            &format!("{models}/crisol.field.access/create"),
            Some(&admin),
            json!({ "values": { "model": "res.partner", "field": "vat", "user_id": ana_id, "level": "hidden" } }),
        )
        .await;
    let (_, partner, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/create"),
            Some(&admin),
            json!({ "values": { "name": "Acme", "vat": "20100" } }),
        )
        .await;
    let partner_id = partner["id"].as_i64().unwrap();

    let ana_cookie = server.login("ana", "ana-password").await;
    let (_, fields, _) = server
        .call(
            "GET",
            &format!("{models}/res.partner/fields"),
            Some(&ana_cookie),
            json!(null),
        )
        .await;
    assert!(
        fields.get("vat").is_none() && fields.get("name").is_some(),
        "hidden fields leave the metadata"
    );
    let (_, read, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/read"),
            Some(&ana_cookie),
            json!({ "ids": [partner_id], "fields": [] }),
        )
        .await;
    assert!(read["records"][0].get("vat").is_none());
    let (_, view, _) = server
        .call(
            "GET",
            &format!("{models}/res.partner/views/form"),
            Some(&ana_cookie),
            json!(null),
        )
        .await;
    assert!(
        !view.to_string().contains("\"vat\""),
        "hidden fields leave the views"
    );

    let (status, explained, _) = server
        .call(
            "POST",
            "/api/v1/permissions/explain",
            Some(&admin),
            json!({ "user_id": ana_id, "model": "res.currency", "operation": "create" }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{explained}");
    assert_eq!(
        (explained["decision"].as_str(), explained["reason"].as_str()),
        (Some("denied"), Some("no_grant"))
    );
    let (_, explained, _) = server
        .call(
            "POST",
            "/api/v1/permissions/explain",
            Some(&admin),
            json!({ "user_id": ana_id, "model": "res.partner", "operation": "write", "record_id": partner_id }),
        )
        .await;
    assert_eq!(
        (explained["decision"].as_str(), explained["reason"].as_str()),
        (Some("allowed"), Some("granted")),
        "{explained}"
    );
    let (status, _, _) = server
        .call(
            "POST",
            "/api/v1/permissions/explain",
            Some(&ana_cookie),
            json!({ "user_id": admin_id, "model": "res.partner", "operation": "read" }),
        )
        .await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "only permission readers explain"
    );
    let (_, simulated, _) = server
        .call(
            "POST",
            "/api/v1/permissions/simulate",
            Some(&admin),
            json!({ "user_id": ana_id, "models": ["res.partner", "res.currency"] }),
        )
        .await;
    assert_eq!(simulated["models"][0]["model"], "res.currency");
    assert_eq!(simulated["models"][1]["fields"], json!([["vat", "hidden"]]));
    let (status, session) = server
        .call_simulating("GET", "/api/v1/session", &admin, ana_id, json!(null))
        .await;
    assert_eq!(
        (status, session["user"]["login"].as_str()),
        (StatusCode::OK, Some("ana"))
    );

    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/export"),
            Some(&ana_cookie),
            json!({ "ids": [partner_id], "fields": ["name"] }),
        )
        .await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "exporting needs the export privilege"
    );
    let (status, exported, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/export"),
            Some(&admin),
            json!({ "ids": [partner_id], "fields": ["name"] }),
        )
        .await;
    assert_eq!(
        (status, exported["records"][0]["name"].as_str()),
        (StatusCode::OK, Some("Acme"))
    );
    let (_, operations, _) = server
        .call(
            "GET",
            "/api/v1/permissions/operations/res.partner",
            Some(&admin),
            json!(null),
        )
        .await;
    assert!(
        operations
            .as_array()
            .unwrap()
            .iter()
            .any(|operation| operation["name"] == "archive")
    );
    let (_, privileges, _) = server
        .call(
            "GET",
            "/api/v1/permissions/privileges",
            Some(&ana_cookie),
            json!(null),
        )
        .await;
    assert!(
        privileges["categories"]
            .as_array()
            .is_some_and(|categories| categories.len() >= 3),
        "{privileges}"
    );
    let (status, review, _) = server
        .call(
            "GET",
            &format!("/api/v1/permissions/grants/{}/review", grant["id"]),
            Some(&admin),
            json!(null),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{review}");
    assert!(review["uses_index"].is_boolean());
    let (_, history, _) = server
        .call(
            "POST",
            &format!("{models}/audit.log/search_read"),
            Some(&admin),
            json!({ "domain": [["model", "=", "crisol.grant"]], "fields": ["operation"] }),
        )
        .await;
    assert_eq!(
        history["total"], 1,
        "permission changes are in the audit log"
    );
}

#[tokio::test]
async fn technical_features_show_in_developer_mode_to_internal_users_only() {
    let server = TestServer::start("api_developer_mode").await;
    let admin = server.login("admin", "admin-password").await;
    let technical_features = server.reference("base.group_no_one").await;
    let internal_user = server.reference("base.group_user").await;
    let portal = server.reference("base.group_portal").await;
    let contacts = server.reference("base.action_partners").await;
    let models = "/api/v1/models";
    let create = |model: &str, values: Value| {
        let server = &server;
        let admin = admin.clone();
        let path = format!("{models}/{model}/create");
        async move {
            let (status, created, _) = server
                .call("POST", &path, Some(&admin), json!({ "values": values }))
                .await;
            assert_eq!(status, StatusCode::OK, "{created}");
            created["id"].as_i64().unwrap()
        }
    };
    let tools = create(
        "ir.ui.menu",
        json!({ "name": "Debug Tools", "sequence": 1 }),
    )
    .await;
    create(
        "ir.ui.menu",
        json!({ "name": "Debug Contacts", "parent_id": tools, "action_id": contacts, "group_ids": [technical_features] }),
    )
    .await;
    let shared = create(
        "ir.ui.menu",
        json!({ "name": "Shared Tools", "sequence": 2 }),
    )
    .await;
    create(
        "ir.ui.menu",
        json!({ "name": "Shared Contacts", "parent_id": shared, "action_id": contacts }),
    )
    .await;
    create(
        "ir.ui.menu",
        json!({ "name": "Shared Debug Contacts", "parent_id": shared, "action_id": contacts, "group_ids": [technical_features] }),
    )
    .await;
    for (login, group) in [("ana", internal_user), ("pablo", portal)] {
        create(
            "res.users",
            json!({ "name": login, "login": login, "company_id": 1, "company_ids": [1], "group_ids": [group] }),
        )
        .await;
        server
            .set_password(login, &format!("{login}-password"))
            .await;
    }
    let ana = server.login("ana", "ana-password").await;
    let pablo = server.login("pablo", "pablo-password").await;

    for cookie in [&admin, &ana] {
        let names = server.menu_names(cookie, false).await;
        assert!(
            !names.iter().any(|name| name.contains("Debug")),
            "without developer mode a menu whose children are all hidden is hidden too: {names:?}"
        );
        assert!(names.contains(&"Shared Contacts".to_owned()), "{names:?}");
        let names = server.menu_names(cookie, true).await;
        for expected in ["Debug Tools", "Debug Contacts", "Shared Debug Contacts"] {
            assert!(names.contains(&expected.to_owned()), "{names:?}");
        }
    }
    for developer_mode in [false, true] {
        let names = server.menu_names(&pablo, developer_mode).await;
        assert!(
            !names.iter().any(|name| name.contains("Debug")),
            "portal users have no Technical Features: {names:?}"
        );
    }
}

#[tokio::test]
async fn settings_menus_of_technical_features_need_developer_mode() {
    let server = TestServer::start("api_settings_menus").await;
    let admin = server.login("admin", "admin-password").await;
    let reserved = [
        "Técnico",
        "Traducciones",
        "Grupos",
        "Privilegios",
        "Secuencias",
        "Automatización",
        "Acciones planificadas",
        "Activadores de tareas programadas",
        "Trabajos",
    ];
    let names = server.menu_names(&admin, false).await;
    for expected in [
        "Ajustes",
        "Usuarios y compañías",
        "Usuarios",
        "Ajustes generales",
        "Contactos",
        "Monedas",
        "Aplicaciones",
        "Aplicaciones principales",
    ] {
        assert!(
            names.contains(&expected.to_owned()),
            "{expected}: {names:?}"
        );
    }
    for hidden in reserved {
        assert!(!names.contains(&hidden.to_owned()), "{hidden}: {names:?}");
    }
    let names = server.menu_names(&admin, true).await;
    for shown in reserved {
        assert!(names.contains(&shown.to_owned()), "{shown}: {names:?}");
    }
    assert_eq!(
        names.iter().filter(|name| *name == "Técnico").count(),
        1,
        "{names:?}"
    );
}

#[tokio::test]
async fn api_keys_authenticate_as_bearer_tokens() {
    let server = TestServer::start("api_bearer").await;
    let cookie = server.login("admin", "admin-password").await;
    let (status, _, _) = server
        .call(
            "POST",
            "/api/v1/models/res.users.apikeys/call/generate",
            Some(&cookie),
            json!({ "ids": [], "arguments": { "name": "Integration" } }),
        )
        .await;
    assert_eq!(
        status,
        StatusCode::NOT_FOUND,
        "keys are only made through the identity check"
    );
    let admin = server.reference("base.user_admin").await;
    let mut environment = server.database.environment().await;
    let key = ApiKeyAuthenticator::generate(&mut environment, admin, "Integration", None, None)
        .await
        .unwrap();
    environment.commit().await.unwrap();
    let session = |authorization: String| {
        Request::builder()
            .method("GET")
            .uri("/api/v1/session")
            .header(header::AUTHORIZATION, authorization)
            .body(Body::empty())
            .unwrap()
    };
    let response = server
        .router
        .clone()
        .oneshot(session(format!("Bearer {key}")))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["user"]["login"], "admin");
    let refused = server
        .router
        .clone()
        .oneshot(session("Bearer not-a-key".to_owned()))
        .await
        .unwrap();
    assert_eq!(refused.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn favorites_are_private_or_shared() {
    let server = TestServer::start("api_favorites").await;
    let admin = server.login("admin", "admin-password").await;
    let internal_user = server.reference("base.group_user").await;
    let models = "/api/v1/models";
    for login in ["ana", "bob"] {
        let (status, created, _) = server
            .call(
                "POST",
                &format!("{models}/res.users/create"),
                Some(&admin),
                json!({ "values": { "name": login, "login": login, "company_id": 1, "company_ids": [1], "group_ids": [internal_user] } }),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{created}");
        server.set_password(login, "user-password").await;
    }
    let ana = server.login("ana", "user-password").await;
    let bob = server.login("bob", "user-password").await;
    let (_, session, _) = server
        .call("GET", "/api/v1/session", Some(&ana), json!(null))
        .await;
    let ana_id = session["user"]["id"].as_i64().unwrap();
    for (name, users) in [("Mine", json!([ana_id])), ("Everyone's", json!([]))] {
        let (status, created, _) = server
            .call(
                "POST",
                &format!("{models}/ir.filters/create"),
                Some(&ana),
                json!({ "values": { "name": name, "model_id": "res.partner", "domain": "[[\"is_company\", \"=\", true]]", "user_ids": users } }),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{created}");
    }
    let names = |found: &Value| -> Vec<String> {
        found["records"]
            .as_array()
            .unwrap()
            .iter()
            .map(|record| record["name"].as_str().unwrap().to_owned())
            .collect()
    };
    let request = json!({ "domain": [["model_id", "=", "res.partner"]], "fields": ["name"], "order": "name" });
    let (_, mine, _) = server
        .call(
            "POST",
            &format!("{models}/ir.filters/search_read"),
            Some(&ana),
            request.clone(),
        )
        .await;
    assert_eq!(names(&mine), ["Everyone's", "Mine"]);
    let (_, theirs, _) = server
        .call(
            "POST",
            &format!("{models}/ir.filters/search_read"),
            Some(&bob),
            request,
        )
        .await;
    assert_eq!(
        names(&theirs),
        ["Everyone's"],
        "private favorites stay private"
    );
}

#[tokio::test]
async fn onchange_recomputes_the_computed_fields_of_a_form() {
    let server = TestServer::start("api_onchange").await;
    let cookie = server.login("admin", "admin-password").await;
    let (status, body, _) = server
        .call(
            "POST",
            "/api/v1/models/res.partner/onchange",
            Some(&cookie),
            json!({
                "values": { "id": false, "name": "Acme Corp", "is_company": true, "type": "contact" },
                "field": "name"
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["values"]["complete_name"], "Acme Corp");
    assert_eq!(body["values"]["commercial_company_name"], "Acme Corp");
    assert!(
        body["values"].get("name").is_none(),
        "only what changed comes back"
    );
    let (_, fields, _) = server
        .call(
            "GET",
            "/api/v1/models/res.partner/fields",
            Some(&cookie),
            json!(null),
        )
        .await;
    let (_, new_record, _) = server
        .call(
            "POST",
            "/api/v1/models/res.partner/onchange",
            Some(&cookie),
            json!({ "values": { "is_company": true } }),
        )
        .await;
    assert_eq!(new_record["values"]["company_type"], "company");
    assert_eq!(new_record["values"]["lang"], "es_PE");
    assert_eq!(new_record["values"]["type"], "contact");
    assert_eq!(new_record["values"]["active"], true);
    assert_eq!(fields["complete_name"]["store"], true);
    assert!(
        fields["complete_name"]["depends"]
            .as_array()
            .unwrap()
            .contains(&json!("name"))
    );
}

#[tokio::test]
async fn address_fields_follow_the_format_of_the_company_country() {
    let server = TestServer::start("api_address_format").await;
    let cookie = server.login("admin", "admin-password").await;
    // The contact's own address block, the first of the form (its lines' form has another).
    let address_fields = |arch: &Value| -> Vec<String> {
        fn find(node: &Value, found: &mut Vec<String>) {
            if !found.is_empty() {
                return;
            }
            let is_address = node["attrs"]["class"]
                .as_str()
                .is_some_and(|classes| classes.contains("o_address_format"));
            if is_address {
                for child in node["children"].as_array().into_iter().flatten() {
                    if let Some(name) = child["attrs"]["name"].as_str() {
                        found.push(name.to_owned());
                    }
                }
                return;
            }
            for child in node["children"].as_array().into_iter().flatten() {
                find(child, found);
            }
        }
        let mut found = Vec::new();
        find(arch, &mut found);
        found
    };
    for (code, expected) in [
        (
            "ES",
            ["street", "street2", "zip", "city", "state_id", "country_id"],
        ),
        (
            "US",
            ["street", "street2", "city", "state_id", "zip", "country_id"],
        ),
    ] {
        let country = server.country(&cookie, code).await;
        let (status, _, _) = server
            .call(
                "POST",
                "/api/v1/models/res.company/write",
                Some(&cookie),
                json!({ "ids": [1], "values": { "country_id": country } }),
            )
            .await;
        assert_eq!(status, StatusCode::OK);
        let (_, form, _) = server
            .call(
                "GET",
                "/api/v1/models/res.partner/views/form",
                Some(&cookie),
                json!(null),
            )
            .await;
        assert_eq!(address_fields(&form["arch"]), expected, "{code}");
    }
    let (_, form, _) = server
        .call(
            "GET",
            "/api/v1/models/res.partner/views/form",
            Some(&cookie),
            json!(null),
        )
        .await;
    let vat_label = |node: &Value| -> Option<String> {
        fn find(node: &Value) -> Option<String> {
            if node["tag"] == "field" && node["attrs"]["name"] == "vat" {
                return node["attrs"]["string"].as_str().map(str::to_owned);
            }
            node["children"].as_array()?.iter().find_map(find)
        }
        find(node)
    };
    assert_eq!(
        vat_label(&form["arch"]).as_deref(),
        None,
        "the United States have no tax ID label"
    );
    let peru = server.country(&cookie, "PE").await;
    server
        .call(
            "POST",
            "/api/v1/models/res.company/write",
            Some(&cookie),
            json!({ "ids": [1], "values": { "country_id": peru } }),
        )
        .await;
    let (_, form, _) = server
        .call(
            "GET",
            "/api/v1/models/res.partner/views/form",
            Some(&cookie),
            json!(null),
        )
        .await;
    assert_eq!(
        vat_label(&form["arch"]).as_deref(),
        Some("RUC"),
        "the tax ID is called as the company's country does"
    );
}

#[tokio::test]
async fn requests_run_in_the_user_timezone() {
    let server = TestServer::start("api_timezone").await;
    let cookie = server.login("admin", "admin-password").await;
    let models = "/api/v1/models";
    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/write"),
            Some(&cookie),
            json!({ "ids": [1], "values": { "tz": "America/Lima" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (_, created, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/create"),
            Some(&cookie),
            json!({ "values": { "name": "Acme" } }),
        )
        .await;
    let (_, read, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/read"),
            Some(&cookie),
            json!({ "ids": [created["id"]], "fields": ["tz", "lang"] }),
        )
        .await;
    assert_eq!(read["records"][0]["tz"], "America/Lima");
    assert_eq!(read["records"][0]["lang"], "es_PE");
}

#[tokio::test]
async fn explain_access_answers_an_administrator_about_another_user() {
    let server = TestServer::start("api_access_explain").await;
    let cookie = server.login("admin", "admin-password").await;
    let models = "/api/v1/models";
    let (_, user, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/create"),
            Some(&cookie),
            json!({ "values": { "name": "Eva", "login": "eva" } }),
        )
        .await;
    let (_, partner_model, _) = server
        .call(
            "POST",
            &format!("{models}/ir.model/search_read"),
            Some(&cookie),
            json!({ "domain": [["model", "=", "res.partner"]], "fields": ["id"], "limit": 1 }),
        )
        .await;
    let (status, wizard, _) = server
        .call(
            "POST",
            &format!("{models}/crisol.access.explain/create"),
            Some(&cookie),
            json!({ "values": { "user_id": user["id"], "model_id": partner_model["records"][0]["id"], "operation": "write" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{wizard}");
    let (status, explained, _) = server
        .call(
            "POST",
            &format!("{models}/crisol.access.explain/call/action_explain"),
            Some(&cookie),
            json!({ "ids": [wizard["id"]], "arguments": {} }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{explained}");
    let (_, result, _) = server
        .call(
            "POST",
            &format!("{models}/crisol.access.explain/read"),
            Some(&cookie),
            json!({ "ids": [wizard["id"]], "fields": ["decision", "reason"] }),
        )
        .await;
    assert_eq!(
        result["records"][0]["decision"], "denied",
        "the wizard is the administrator's while it explains another user: {result}"
    );
}

#[tokio::test]
async fn an_active_test_false_context_finds_archived_records_too() {
    let server = TestServer::start("api_active_test").await;
    let cookie = server.login("admin", "admin-password").await;
    let models = "/api/v1/models/res.currency";
    let euro = json!([["name", "=", "EUR"]]);
    let (_, found, _) = server
        .call(
            "POST",
            &format!("{models}/search_read"),
            Some(&cookie),
            json!({ "domain": euro, "fields": ["name"], "context": { "active_test": false } }),
        )
        .await;
    server
        .call(
            "POST",
            &format!("{models}/write"),
            Some(&cookie),
            json!({ "ids": [found["records"][0]["id"]], "values": { "active": false } }),
        )
        .await;
    let (_, hidden, _) = server
        .call(
            "POST",
            &format!("{models}/search_read"),
            Some(&cookie),
            json!({ "domain": euro, "fields": ["name"] }),
        )
        .await;
    assert_eq!(hidden["total"], 0, "archived currencies are left out");
    let (_, shown, _) = server
        .call(
            "POST",
            &format!("{models}/search_read"),
            Some(&cookie),
            json!({ "domain": euro, "fields": ["name"], "context": { "active_test": false } }),
        )
        .await;
    assert_eq!(shown["total"], 1);
    let (_, groups, _) = server
        .call(
            "POST",
            &format!("{models}/read_group"),
            Some(&cookie),
            json!({ "domain": euro, "groupby": "active", "context": { "active_test": false } }),
        )
        .await;
    assert_eq!(groups["groups"][0]["count"], 1);
}

#[tokio::test]
async fn my_preferences_change_the_password_and_log_out_the_other_devices() {
    let server = TestServer::start("api_preferences_security").await;
    let cookie = server.login("admin", "admin-password").await;
    let other_device = server.login("admin", "admin-password").await;
    let (_, session, _) = server
        .call("GET", "/api/v1/session", Some(&cookie), json!(null))
        .await;
    let admin = session["user"]["id"].as_i64().unwrap();
    let models = "/api/v1/models";
    let (status, asked, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/call/preference_change_password"),
            Some(&cookie),
            json!({ "ids": [admin], "arguments": {} }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(asked["result"]["res_model"], "res.users.identitycheck");
    let (status, wrong, _) = server
        .call(
            "POST",
            &format!("{models}/res.users.identitycheck/call/run_check"),
            Some(&cookie),
            json!({ "ids": [asked["result"]["res_id"]], "arguments": { "password": "wrong" } }),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{wrong}");
    let (_, dialog, _) = server
        .call(
            "POST",
            &format!("{models}/res.users.identitycheck/call/run_check"),
            Some(&cookie),
            json!({ "ids": [asked["result"]["res_id"]], "arguments": { "password": "admin-password" } }),
        )
        .await;
    assert_eq!(dialog["result"]["res_model"], "change.password.own");
    let (_, wizard, _) = server
        .call(
            "POST",
            &format!("{models}/change.password.own/create"),
            Some(&cookie),
            json!({ "values": {} }),
        )
        .await;
    let (status, changed, _) = server
        .call(
            "POST",
            &format!("{models}/change.password.own/call/change_password"),
            Some(&cookie),
            json!({
                "ids": [wizard["id"]],
                "arguments": { "new_password": "new-secret", "confirm_password": "new-secret" }
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(changed["result"]["tag"], "reload");
    let (status, _, _) = server
        .call(
            "POST",
            "/api/v1/session/login",
            None,
            json!({ "login": "admin", "password": "admin-password" }),
        )
        .await;
    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "the old password no longer works"
    );
    let (status, _, _) = server
        .call("GET", "/api/v1/session", Some(&other_device), json!(null))
        .await;
    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "changing the password logs the other devices out"
    );
    let newest_device = server.login("admin", "new-secret").await;

    let (status, logged_out, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/call/action_revoke_all_devices"),
            Some(&cookie),
            json!({ "ids": [admin], "arguments": {} }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        logged_out["result"]["tag"], "reload",
        "the identity was checked a moment ago"
    );
    for (device, expected) in [
        (&cookie, StatusCode::OK),
        (&other_device, StatusCode::UNAUTHORIZED),
        (&newest_device, StatusCode::UNAUTHORIZED),
    ] {
        let (status, _, _) = server
            .call("GET", "/api/v1/session", Some(device), json!(null))
            .await;
        assert_eq!(status, expected, "only this device stays logged in");
    }
}

#[tokio::test]
async fn groups_with_an_exclamation_mark_are_for_users_without_the_group() {
    let server = TestServer::start("api_excluded_groups").await;
    let admin = server.login("admin", "admin-password").await;
    let plain = server
        .view_field_names(&admin, "ir.module.module", "kanban", false)
        .await;
    assert!(plain.contains(&"summary".to_owned()) && !plain.contains(&"name".to_owned()));
    let technical = server
        .view_field_names(&admin, "ir.module.module", "kanban", true)
        .await;
    assert!(
        technical.contains(&"name".to_owned()) && !technical.contains(&"summary".to_owned()),
        "developer mode shows the technical name instead of the summary, as Odoo's Apps"
    );
    let wizard = server
        .view_field_names(&admin, "base.module.uninstall", "form", false)
        .await;
    assert!(
        wizard.contains(&"summary".to_owned()) && !wizard.contains(&"name".to_owned()),
        "the groups of a field's sub-view apply too: {wizard:?}"
    );
}

#[tokio::test]
async fn administrators_logging_in_save_the_base_url_and_signup_needs_its_module() {
    let server = TestServer::start("server_base_url").await;
    let request = Request::builder()
        .method("POST")
        .uri("/api/v1/session/login")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::HOST, "erp.example.com")
        .header("x-forwarded-proto", "https")
        .extension(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 40000))))
        .body(Body::from(
            json!({"login": "admin", "password": "admin-password"}).to_string(),
        ))
        .unwrap();
    let response = server.router.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let mut environment = server.database.environment().await;
    let rows = environment
        .search_read(
            "ir.config_parameter",
            &Domain::condition("key", DomainOperator::Equal, json!("web.base.url")),
            &["value"],
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(
        rows[0].get("value"),
        Some(&crisol_core::Value::from("https://erp.example.com"))
    );

    let (status, _, _) = server
        .call("GET", "/api/v1/auth/signup?token=abc", None, Value::Null)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "without auth_signup");
}

#[tokio::test]
async fn reports_list_for_their_model_and_print_records() {
    let server = TestServer::start("server_reports").await;
    let mut environment = server.database.environment().await;
    let file = crisol_orm::ModuleDataFile::new(
        "views/test_report.xml",
        r#"<odoo>
            <template id="test_contact_card_template"><t t-foreach="docs" t-as="doc"><h1 t-field="doc.name"/></t></template>
            <record id="test_contact_card" model="ir.actions.report">
                <field name="name">Contact Card</field>
                <field name="model">res.partner</field>
                <field name="report_name">base.test_contact_card_template</field>
                <field name="report_type">qweb-html</field>
                <field name="binding_model_id" ref="base.model_res_partner"/>
            </record>
            <record id="test_company_card" model="ir.actions.report">
                <field name="name">Company Card</field>
                <field name="model">res.partner</field>
                <field name="report_name">base.test_contact_card_template</field>
                <field name="binding_model_id" ref="base.model_res_partner"/>
                <field name="domain">[["is_company", "=", true]]</field>
            </record>
        </odoo>"#,
    );
    crisol_loader::DataFileLoader::load(
        &mut environment,
        "base",
        &file,
        &mut crisol_loader::LoadedIdentifiers::new(),
    )
    .await
    .unwrap();
    let partner = environment
        .create(
            "res.partner",
            vec![FieldValues::new().with("name", "Ana <Lima>")],
        )
        .await
        .unwrap()
        .ids()[0];
    environment.commit().await.unwrap();
    let cookie = server.login("admin", "admin-password").await;

    let (status, reports, _) = server
        .call(
            "GET",
            &format!("/api/v1/reports?model=res.partner&ids={partner}"),
            Some(&cookie),
            Value::Null,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let names: Vec<&str> = reports
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|report| report["name"].as_str())
        .collect();
    assert_eq!(names, ["Contact Card"], "the company card needs a company");
    assert_eq!(reports[0]["xml_id"], "base.test_contact_card");
    assert_eq!(reports[0]["report_type"], "qweb-html");

    let request = Request::builder()
        .uri(format!(
            "/api/v1/report/html/base.test_contact_card?ids={partner}"
        ))
        .header(header::COOKIE, &cookie)
        .body(Body::empty())
        .unwrap();
    let response = server.router.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()[header::CONTENT_TYPE], "text/html");
    assert!(
        response.headers()[header::CONTENT_DISPOSITION]
            .to_str()
            .unwrap()
            .starts_with("inline; filename=\"Contact Card.html\"")
    );
    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&body[..], b"<h1>Ana &lt;Lima&gt;</h1>");

    let (status, error, _) = server
        .call(
            "GET",
            &format!("/api/v1/report/pdf/base.test_company_card?ids={partner}"),
            Some(&cookie),
            Value::Null,
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        error.to_string().contains("--paper-muncher-path"),
        "{error}"
    );

    let many: Vec<i64> = {
        let mut environment = server.database.environment().await;
        let ids = environment
            .create(
                "res.partner",
                (0..21)
                    .map(|number| FieldValues::new().with("name", format!("Contact {number}")))
                    .collect(),
            )
            .await
            .unwrap()
            .ids()
            .to_vec();
        environment.commit().await.unwrap();
        ids
    };
    let ids: Vec<String> = many.iter().map(i64::to_string).collect();
    let (status, queued, _) = server
        .call(
            "GET",
            &format!(
                "/api/v1/report/pdf/base.test_contact_card?ids={}",
                ids.join(",")
            ),
            Some(&cookie),
            Value::Null,
        )
        .await;
    assert_eq!(status, StatusCode::ACCEPTED);
    let job_id = queued["job_id"].as_i64().unwrap();
    let (status, job, _) = server
        .call(
            "GET",
            &format!("/api/v1/report/jobs/{job_id}"),
            Some(&cookie),
            Value::Null,
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(job["state"], "pending");
    assert_eq!(job["ready"], false);
    let (status, _, _) = server
        .call(
            "GET",
            &format!("/api/v1/report/jobs/{job_id}/content"),
            Some(&cookie),
            Value::Null,
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_audit_log_never_keeps_passwords_or_secrets() {
    let server = TestServer::start("api_audit_secrets").await;
    let cookie = server.login("admin", "admin-password").await;
    let (_, session, _) = server
        .call("GET", "/api/v1/session", Some(&cookie), json!(null))
        .await;
    let admin = session["user"]["id"].as_i64().unwrap();
    let models = "/api/v1/models";
    let (_, asked, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/call/preference_change_password"),
            Some(&cookie),
            json!({ "ids": [admin], "arguments": {} }),
        )
        .await;
    server
        .call(
            "POST",
            &format!("{models}/res.users.identitycheck/call/run_check"),
            Some(&cookie),
            json!({ "ids": [asked["result"]["res_id"]], "arguments": { "password": "admin-password" } }),
        )
        .await;
    let (_, wizard, _) = server
        .call(
            "POST",
            &format!("{models}/change.password.own/create"),
            Some(&cookie),
            json!({ "values": {} }),
        )
        .await;
    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/change.password.own/call/change_password"),
            Some(&cookie),
            json!({
                "ids": [wizard["id"]],
                "arguments": { "new_password": "new-secret-1", "confirm_password": "new-secret-1" }
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (status, server_record, _) = server
        .call(
            "POST",
            &format!("{models}/ir.mail_server/create"),
            Some(&cookie),
            json!({ "values": { "name": "Relay", "smtp_host": "smtp.example.com", "smtp_user": "relay", "smtp_pass": "smtp-secret-1" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{server_record}");
    let (_, read, _) = server
        .call(
            "POST",
            &format!("{models}/ir.mail_server/read"),
            Some(&cookie),
            json!({ "ids": [server_record["id"]], "fields": ["smtp_user", "smtp_pass", "smtp_encryption"] }),
        )
        .await;
    let relay = &read["records"][0];
    assert_eq!(relay["smtp_user"], "relay");
    assert!(
        relay.get("smtp_pass").is_none(),
        "the password is write-only: {relay}"
    );
    assert_eq!(
        relay["smtp_encryption"], "starttls_strict",
        "TLS with a checked certificate by default"
    );
    server
        .call(
            "POST",
            &format!("{models}/ir.mail_server/write"),
            Some(&cookie),
            json!({ "ids": [server_record["id"]], "values": { "smtp_pass": "smtp-secret-2" } }),
        )
        .await;
    let (status, parameter, _) = server
        .call(
            "POST",
            &format!("{models}/ir.config_parameter/create"),
            Some(&cookie),
            json!({ "values": { "key": "sms.http.auth_header", "value": "Bearer gateway-secret-1" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{parameter}");
    server
        .call(
            "POST",
            &format!("{models}/ir.config_parameter/write"),
            Some(&cookie),
            json!({ "ids": [parameter["id"]], "values": { "value": "Bearer gateway-secret-2" } }),
        )
        .await;

    let (status, secret_rows, _) = server
        .call(
            "POST",
            &format!("{models}/ir.config_parameter/import"),
            Some(&cookie),
            json!({ "rows": [{ "key": "l10n_pe.lookup_api_key", "value": "imported-secret" }] }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{secret_rows}");
    let (_, audit, _) = server
        .call(
            "POST",
            &format!("{models}/audit.log/search_read"),
            Some(&cookie),
            json!({ "fields": ["model", "method", "changes"] }),
        )
        .await;
    let logged = audit["records"].to_string();
    for secret in [
        "imported-secret",
        "admin-password",
        "new-secret-1",
        "smtp-secret-1",
        "smtp-secret-2",
        "gateway-secret-1",
        "gateway-secret-2",
    ] {
        assert!(
            !logged.contains(secret),
            "`{secret}` is in the audit log: {logged}"
        );
    }
    assert!(
        logged.contains("change_password") && logged.contains("smtp.example.com"),
        "the entries themselves are kept: {logged}"
    );
}

#[tokio::test]
async fn wrong_passwords_lock_the_login_for_a_while() {
    let server = TestServer::start("api_login_attempts").await;
    let wrong = json!({ "login": "admin", "password": "wrong-password" });
    for _ in 0..AttemptKind::FailedLoginByLogin.limit() {
        let (status, _, _) = server
            .call("POST", "/api/v1/session/login", None, wrong.clone())
            .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
    let (status, body, _) = server
        .call(
            "POST",
            "/api/v1/session/login",
            None,
            json!({ "login": "Admin ", "password": "admin-password" }),
        )
        .await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{body}");
    assert_eq!(body["error"]["code"], "too_many_requests");
    for _ in 0..AttemptKind::PasswordResetByLogin.limit() {
        let (status, _, _) = server
            .call(
                "POST",
                "/api/v1/auth/reset_password",
                None,
                json!({ "login": "nobody" }),
            )
            .await;
        assert_ne!(status, StatusCode::TOO_MANY_REQUESTS);
    }
    let (status, _, _) = server
        .call(
            "POST",
            "/api/v1/auth/reset_password",
            None,
            json!({ "login": "nobody" }),
        )
        .await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn answers_carry_the_security_headers() {
    let server = TestServer::start("api_security_headers").await;
    let response = server
        .router
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/session")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let headers = response.headers();
    let policy = headers[header::CONTENT_SECURITY_POLICY].to_str().unwrap();
    assert!(policy.contains("frame-ancestors 'none'") && policy.contains("script-src 'self'"));
    assert_eq!(headers[header::X_FRAME_OPTIONS], "DENY");
    assert_eq!(headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    assert_eq!(headers[header::REFERRER_POLICY], "same-origin");
    assert!(
        headers.get(header::STRICT_TRANSPORT_SECURITY).is_none(),
        "no HSTS over plain HTTP"
    );
}

#[tokio::test]
async fn changes_from_another_site_are_refused() {
    let server = TestServer::start("api_cross_site").await;
    let cookie = server.login("admin", "admin-password").await;
    let send = |method: &str, path: &str, name: &str, value: &str| {
        Request::builder()
            .method(method)
            .uri(path)
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::COOKIE, cookie.as_str())
            .header(header::HOST, "erp.example.com")
            .header(name, value)
            .body(Body::from(
                json!({ "values": { "name": "Forged" } }).to_string(),
            ))
            .unwrap()
    };
    let create = "/api/v1/models/res.partner/create";
    for (name, value, expected) in [
        ("sec-fetch-site", "cross-site", StatusCode::FORBIDDEN),
        ("sec-fetch-site", "same-site", StatusCode::FORBIDDEN),
        ("origin", "https://evil.example.com", StatusCode::FORBIDDEN),
        ("sec-fetch-site", "same-origin", StatusCode::OK),
        ("origin", "https://erp.example.com", StatusCode::OK),
    ] {
        let response = server
            .router
            .clone()
            .oneshot(send("POST", create, name, value))
            .await
            .unwrap();
        assert_eq!(response.status(), expected, "{name}: {value}");
    }
    let report = server
        .router
        .clone()
        .oneshot(send(
            "GET",
            "/api/v1/report/pdf/base.anything/1",
            "sec-fetch-site",
            "cross-site",
        ))
        .await
        .unwrap();
    assert_eq!(
        report.status(),
        StatusCode::FORBIDDEN,
        "printing creates jobs"
    );
    let read = server
        .router
        .clone()
        .oneshot(send(
            "GET",
            "/api/v1/session",
            "sec-fetch-site",
            "cross-site",
        ))
        .await
        .unwrap();
    assert_eq!(
        read.status(),
        StatusCode::OK,
        "reads are left to SameSite and CORS"
    );
}

#[tokio::test]
async fn forwarded_addresses_are_only_believed_from_trusted_proxies() {
    let server = TestServer::start("api_forwarded_headers").await;
    let login = |peer: [u8; 4], forwarded_for: &str| {
        Request::builder()
            .method("POST")
            .uri("/api/v1/session/login")
            .header(header::CONTENT_TYPE, "application/json")
            .header("x-forwarded-for", forwarded_for)
            .header("x-real-ip", "10.9.9.9")
            .extension(ConnectInfo(SocketAddr::from((peer, 40000))))
            .body(Body::from(
                json!({"login": "admin", "password": "admin-password"}).to_string(),
            ))
            .unwrap()
    };
    for (peer, forwarded_for) in [
        ([203, 0, 113, 7], "10.9.9.9"),
        ([127, 0, 0, 1], "10.9.9.9, 198.51.100.1, 127.0.0.1"),
    ] {
        let response = server
            .router
            .clone()
            .oneshot(login(peer, forwarded_for))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }
    let mut environment = server.database.environment().await;
    let mut addresses: Vec<String> = environment
        .search_read(
            "res.device",
            &Domain::all(),
            &["ip_address"],
            &SearchOptions::new(),
        )
        .await
        .unwrap()
        .iter()
        .filter_map(|row| row.get("ip_address").and_then(crisol_core::Value::as_text))
        .map(str::to_owned)
        .collect();
    addresses.sort();
    assert_eq!(
        addresses,
        vec!["198.51.100.1".to_owned(), "203.0.113.7".to_owned()],
        "an untrusted peer is itself the client; a trusted proxy names the client it saw"
    );
}

#[tokio::test]
async fn seeing_as_another_user_is_logged_read_only_and_bounded() {
    let server = TestServer::start("api_see_as").await;
    let admin = server.login("admin", "admin-password").await;
    let models = "/api/v1/models";
    let internal_user = server.reference("base.group_user").await;
    let (_, payroll, _) = server
        .call(
            "POST",
            &format!("{models}/res.groups/create"),
            Some(&admin),
            json!({ "values": { "name": "Payroll" } }),
        )
        .await;
    let mut users = Vec::new();
    for (login, groups) in [
        ("bob", vec![internal_user]),
        (
            "carla",
            vec![internal_user, payroll["id"].as_i64().unwrap()],
        ),
    ] {
        let (_, user, _) = server
            .call(
                "POST",
                &format!("{models}/res.users/create"),
                Some(&admin),
                json!({ "values": { "name": login, "login": login, "company_id": 1, "company_ids": [1], "group_ids": groups } }),
            )
            .await;
        users.push(user["id"].as_i64().unwrap());
    }
    let (bob, carla) = (users[0], users[1]);
    server.set_password("bob", "bob-password").await;

    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/call/action_see_as"),
            Some(&admin),
            json!({ "ids": [bob], "arguments": {} }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (_, audit, _) = server
        .call(
            "POST",
            &format!("{models}/audit.log/search_read"),
            Some(&admin),
            json!({ "domain": [["operation", "=", "simulate"]], "fields": ["record_ids", "user_id"] }),
        )
        .await;
    assert_eq!(audit["records"][0]["record_ids"], json!([bob]), "{audit}");

    let (status, _) = server
        .call_simulating(
            "POST",
            &format!("{models}/res.partner/create"),
            &admin,
            bob,
            json!({ "values": { "name": "Simulated" } }),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "bob may not create contacts");
    let (status, _) = server
        .call_simulating(
            "POST",
            &format!("{models}/res.users/write"),
            &admin,
            bob,
            json!({ "ids": [bob], "values": { "signature": "<p>Simulated</p>" } }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "a simulated write is tried...");
    let (_, read, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/read"),
            Some(&admin),
            json!({ "ids": [bob], "fields": ["signature"] }),
        )
        .await;
    assert_eq!(
        read["records"][0]["signature"],
        json!(false),
        "...and rolled back"
    );
    let (status, refused) = server
        .call_simulating(
            "POST",
            &format!("{models}/res.users/call/preference_save"),
            &admin,
            bob,
            json!({ "ids": [bob], "arguments": {} }),
        )
        .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
    let (status, _) = server
        .call_simulating("GET", "/api/v1/session", &admin, carla, json!(null))
        .await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "carla has a group the administrator lacks"
    );
    let bob_cookie = server.login("bob", "bob-password").await;
    let (status, _) = server
        .call_simulating("GET", "/api/v1/session", &bob_cookie, carla, json!(null))
        .await;
    assert_eq!(
        status,
        StatusCode::FORBIDDEN,
        "only permission readers see as others"
    );
}

#[tokio::test]
async fn unlink_import_and_database_constraints_answer_over_http() {
    let server = TestServer::start("api_unlink_import").await;
    let cookie = server.login("admin", "admin-password").await;
    let models = "/api/v1/models";
    let (status, imported, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/import"),
            Some(&cookie),
            json!({ "rows": [{ "name": "Imported A" }, { "name": "Imported B" }] }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{imported}");
    let ids = imported["ids"].as_array().unwrap().clone();
    assert_eq!(ids.len(), 2);
    let (status, _, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/unlink"),
            Some(&cookie),
            json!({ "ids": [ids[0]] }),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    let (_, remaining, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/search_read"),
            Some(&cookie),
            json!({ "domain": [["name", "like", "Imported"]], "fields": ["name"] }),
        )
        .await;
    assert_eq!(remaining["records"][0]["id"], ids[1]);
    assert_eq!(remaining["total"], 1);

    let (_, audit, _) = server
        .call(
            "POST",
            &format!("{models}/audit.log/search_read"),
            Some(&cookie),
            json!({ "fields": ["operation", "method", "changes"] }),
        )
        .await;
    let logged = audit["records"].to_string();
    assert!(
        logged.contains("\"unlink\"") && logged.contains("Imported A"),
        "{logged}"
    );

    let (status, duplicated, _) = server
        .call(
            "POST",
            &format!("{models}/res.users/create"),
            Some(&cookie),
            json!({ "values": { "name": "Second admin", "login": "admin" } }),
        )
        .await;
    assert_eq!(
        (status, duplicated["error"]["code"].as_str()),
        (StatusCode::UNPROCESSABLE_ENTITY, Some("validation")),
        "a unique violation (23505) is a validation error: {duplicated}"
    );
    let (_, country, _) = server
        .call(
            "POST",
            &format!("{models}/res.country/create"),
            Some(&cookie),
            json!({ "values": { "name": "Testland", "code": "XZ" } }),
        )
        .await;
    assert!(country["id"].is_i64(), "{country}");
    server
        .call(
            "POST",
            &format!("{models}/res.partner/create"),
            Some(&cookie),
            json!({ "values": { "name": "Testlander", "country_id": country["id"] } }),
        )
        .await;
    let (status, used, _) = server
        .call(
            "POST",
            &format!("{models}/res.country/unlink"),
            Some(&cookie),
            json!({ "ids": [country["id"]] }),
        )
        .await;
    assert_eq!(
        (status, used["error"]["code"].as_str()),
        (StatusCode::UNPROCESSABLE_ENTITY, Some("validation")),
        "a foreign key violation (23503) is a validation error: {used}"
    );

    let (_, tag, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner.category/create"),
            Some(&cookie),
            json!({ "values": { "name": "VIP" } }),
        )
        .await;
    let (status, tagged, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/write"),
            Some(&cookie),
            json!({ "ids": [ids[1]], "values": { "category_id": [tag["id"], tag["id"]] } }),
        )
        .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "repeated many2many ids link once: {tagged}"
    );
    let (_, read, _) = server
        .call(
            "POST",
            &format!("{models}/res.partner/read"),
            Some(&cookie),
            json!({ "ids": [ids[1]], "fields": ["category_id"] }),
        )
        .await;
    assert_eq!(read["records"][0]["category_id"], json!([tag["id"]]));
}

#[tokio::test]
async fn the_openapi_document_lists_every_route() {
    let server = TestServer::start("api_openapi").await;
    let (status, document, _) = server
        .call("GET", "/api/openapi.json", None, Value::Null)
        .await;
    assert_eq!(status, StatusCode::OK);
    let documented: Vec<String> = document["paths"]
        .as_object()
        .unwrap()
        .keys()
        .map(|path| TestServer::route_shape(path))
        .collect();
    let router = include_str!("../../src/crisol_server.rs");
    let mut missing = Vec::new();
    for line in router.lines().map(str::trim) {
        let Some(rest) = line.strip_prefix(".route(\"") else {
            continue;
        };
        let path = rest.split('"').next().unwrap();
        let full = if path.starts_with("/api/") {
            path.to_owned()
        } else {
            format!("/api/v1{path}")
        };
        if full != "/api/openapi.json" && !documented.contains(&TestServer::route_shape(&full)) {
            missing.push(full);
        }
    }
    assert!(
        missing.is_empty(),
        "routes missing from openapi.json: {missing:?}"
    );
}
