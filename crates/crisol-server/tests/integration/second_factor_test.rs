use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use crisol_core::ModuleManifest;
use crisol_core::{BoxFuture, Domain, DomainOperator, FieldValues};
use crisol_loader::{LanguageInstaller, ModuleInstaller, TranslationCatalog, TranslationOverwrite};
use crisol_module_base::BaseModule;
use crisol_orm::{
    DiskAttachmentStore, Environment, MethodDefinition, MethodExposure, MethodHandler, Module,
    NextMethod, OrmError, RecordSet, RegistryBuilder, RegistryHandle, SearchOptions,
};
use crisol_security::{AttemptLimiter, Authenticator, PermissionEngine};
use crisol_server::{CrisolServer, FieldLabelCache, RequestStatistics, ServerState};
use crisol_testkit::{DatabaseTemplate, TestDatabase};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

/// A second factor that wants the code 123456, trusts the browser holding
/// `trusted-key` and cannot send its code, as `auth_totp` declares its
/// methods; its signup links all open the administrator's account.
struct FakeSecondFactor {
    answer: fn(&Value, &str) -> Value,
}

impl MethodHandler for FakeSecondFactor {
    fn call<'a>(
        &'a self,
        environment: &'a mut Environment,
        _records: RecordSet,
        arguments: Value,
        _next: NextMethod,
    ) -> BoxFuture<'a, Result<serde_json::Value, OrmError>> {
        let answer = (self.answer)(&arguments, environment.language());
        Box::pin(async move { Ok(answer) })
    }
}

struct FakeSecondFactorModule;

impl FakeSecondFactorModule {
    const NAME: &'static str = "fake_second_factor";

    fn method(registry: &mut RegistryBuilder, name: &str, answer: fn(&Value, &str) -> Value) {
        registry.method(
            "res.users",
            name,
            MethodDefinition::new(
                Arc::new(FakeSecondFactor { answer }),
                MethodExposure::Private,
                name,
            ),
        );
    }
}

impl Module for FakeSecondFactorModule {
    fn manifest(&self) -> ModuleManifest {
        ModuleManifest::new(Self::NAME, "1.0.0", "A second factor for tests").depends(&["base"])
    }

    fn register(&self, registry: &mut RegistryBuilder) {
        Self::method(registry, "mfa_type", |_, _| json!("totp"));
        Self::method(registry, "mfa_trusted_device", |arguments, _| {
            json!(arguments["key"] == "trusted-key")
        });
        Self::method(
            registry,
            "mfa_prepare",
            |_, _| json!({"error": "No outgoing mail server is configured."}),
        );
        Self::method(registry, "mfa_check", |arguments, language| {
            if arguments["code"] == "123456" {
                json!({"ok": true})
            } else {
                json!({"error": format!("Verification failed, please double-check the 6-digit code ({language})")})
            }
        });
        Self::method(registry, "signup", |_, _| json!("admin"));
        Self::method(
            registry,
            "mfa_trust_device",
            |_, _| json!({"key": "trusted-key", "max_age": 7_776_000}),
        );
    }
}

async fn router(name: &str) -> (Router, TestDatabase) {
    let modules: Vec<&dyn Module> = vec![&BaseModule, &FakeSecondFactorModule];
    let requested = [BaseModule::NAME, FakeSecondFactorModule::NAME];
    let template =
        DatabaseTemplate::prepare("server_second_factor", async |pool: &sqlx::PgPool| {
            let registry = TestDatabase::registry_of(&modules, &requested);
            let mut environment = Environment::begin(registry, pool).await.unwrap();
            ModuleInstaller::install(&mut environment, &modules)
                .await
                .unwrap();
            Authenticator::set_password(&mut environment, "admin", "admin-password")
                .await
                .unwrap();
            let translations = TranslationCatalog::from_modules(&modules).unwrap();
            LanguageInstaller::install(
                &mut environment,
                &translations,
                &["es_PE".to_owned()],
                TranslationOverwrite::UpdatableRecords,
            )
            .await
            .unwrap();
            let admin = environment
                .search(
                    "res.users",
                    &Domain::condition("login", DomainOperator::Equal, json!("admin")),
                    &SearchOptions::new(),
                )
                .await
                .unwrap();
            admin
                .write(&mut environment, FieldValues::new().with("lang", "es_PE"))
                .await
                .unwrap();
            environment.commit().await.unwrap();
        })
        .await;
    let database = TestDatabase::from_template(&template, name, &modules, &requested).await;
    let state = ServerState {
        registry: RegistryHandle::new(database.registry.clone()),
        modules: Arc::new(vec![Arc::new(BaseModule), Arc::new(FakeSecondFactorModule)]),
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
    (CrisolServer::router(state, None), database)
}

/// Status, body and the cookies set, `name=value` each.
async fn post(
    router: &Router,
    path: &str,
    cookies: &[&str],
    body: Value,
) -> (StatusCode, Value, Vec<String>) {
    let mut request = Request::builder()
        .method("POST")
        .uri(path)
        .header(header::CONTENT_TYPE, "application/json");
    if !cookies.is_empty() {
        request = request.header(header::COOKIE, cookies.join("; "));
    }
    let response = router
        .clone()
        .oneshot(request.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let set_cookies = response
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .filter_map(|value| value.split(';').next())
        .map(str::to_owned)
        .collect();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        set_cookies,
    )
}

async fn get_session(router: &Router, cookie: &str) -> StatusCode {
    let request = Request::builder()
        .uri("/api/v1/session")
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();
    router.clone().oneshot(request).await.unwrap().status()
}

#[tokio::test]
async fn a_second_factor_holds_the_session_until_the_code_is_right() {
    let (router, _database) = router("second_factor_code").await;
    let credentials = json!({"login": "admin", "password": "admin-password"});
    let (status, body, cookies) = post(&router, "/api/v1/session/login", &[], credentials).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({"mfa": "totp", "error": "No outgoing mail server is configured."})
    );
    let pending = cookies[0].clone();
    let (status, body, _) = post(
        &router,
        "/api/v1/session/mfa/resend",
        &[&pending],
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        body["error"]["message"],
        "No outgoing mail server is configured."
    );
    assert!(pending.starts_with("crisol_session="));
    assert_eq!(
        get_session(&router, &pending).await,
        StatusCode::UNAUTHORIZED
    );

    let (status, body, _) = post(
        &router,
        "/api/v1/session/mfa",
        &[&pending],
        json!({"code": "000000"}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        body["error"]["message"]
            .as_str()
            .unwrap()
            .ends_with("6-digit code (es_PE)"),
        "the second step speaks the user's language: {body}"
    );
    assert_eq!(
        get_session(&router, &pending).await,
        StatusCode::UNAUTHORIZED
    );

    let (status, body, cookies) = post(
        &router,
        "/api/v1/session/mfa",
        &[&pending],
        json!({"code": "123456", "remember": true}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["user"]["login"], "admin");
    assert!(cookies.contains(&"td_id=trusted-key".to_owned()));
    assert_eq!(get_session(&router, &pending).await, StatusCode::OK);

    let (status, _, _) = post(
        &router,
        "/api/v1/session/mfa",
        &[&pending],
        json!({"code": "123456"}),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "the session is not pending any more"
    );
}

#[tokio::test]
async fn a_trusted_browser_skips_the_second_factor() {
    let (router, _database) = router("second_factor_trusted").await;
    let credentials = json!({"login": "admin", "password": "admin-password"});
    let (status, body, cookies) = post(
        &router,
        "/api/v1/session/login",
        &["td_id=trusted-key"],
        credentials.clone(),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["user"]["login"], "admin");
    assert_eq!(get_session(&router, &cookies[0]).await, StatusCode::OK);
    let (_, body, _) = post(
        &router,
        "/api/v1/session/login",
        &["td_id=forged"],
        credentials,
    )
    .await;
    assert_eq!(body["mfa"], "totp");
    let (status, _, _) = post(
        &router,
        "/api/v1/session/mfa",
        &[],
        json!({"code": "123456"}),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_signup_link_asks_for_the_second_factor_too() {
    let (router, _database) = router("second_factor_signup").await;
    let (status, body, cookies) = post(
        &router,
        "/api/v1/auth/signup",
        &[],
        json!({"token": "reset-token", "password": "admin-password"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["mfa"], "totp", "{body}");
    let pending = cookies[0].clone();
    assert_eq!(
        get_session(&router, &pending).await,
        StatusCode::UNAUTHORIZED,
        "the link alone opens no session"
    );
    let (status, body, _) = post(
        &router,
        "/api/v1/session/mfa",
        &[&pending],
        json!({"code": "123456"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["user"]["login"], "admin");
    assert_eq!(get_session(&router, &pending).await, StatusCode::OK);
}
