use std::sync::Arc;

use crisol_core::{Domain, FieldValues, Value as FieldValue};
use crisol_loader::{
    DataFileLoader, LanguageInstaller, LoadedIdentifiers, ModuleInstaller, TranslationCatalog,
    TranslationOverwrite,
};
use crisol_module_auth_totp::AuthTotpModule;
use crisol_module_base::BaseModule;
use crisol_module_web::WebModule;
use crisol_orm::{
    DiskAttachmentStore, Environment, Module, ModuleDataFile, RegistryHandle, SearchOptions,
};
use crisol_security::{AttemptLimiter, Authenticator, PermissionEngine};
use crisol_server::{CrisolServer, FieldLabelCache, RequestStatistics, ServerState};
use crisol_testkit::{DatabaseTemplate, TestDatabase};
use serde_json::json;

use super::ApiTestClient;

/// The server the API snapshots are taken on: `base`, `web` (a module
/// route) and `auth_totp` (the second factor), the administrator in
/// Spanish (Peru) and `demo`, an internal user who manages contacts, in
/// English.
pub(crate) struct SnapshotServer {
    pub(crate) client: ApiTestClient,
    pub(crate) database: TestDatabase,
}

impl SnapshotServer {
    const TEMPLATE: &'static str = "server_api_snapshots";
    pub(crate) const ADMIN_PASSWORD: &'static str = "admin-password";
    pub(crate) const DEMO_PASSWORD: &'static str = "demo-password";
    const MAX_UPLOAD: usize = 64 * 1024;

    fn modules() -> Vec<Arc<dyn Module>> {
        vec![
            Arc::new(BaseModule),
            Arc::new(WebModule),
            Arc::new(AuthTotpModule),
        ]
    }

    pub(crate) async fn start(name: &str) -> Self {
        let owned = Self::modules();
        let modules: Vec<&dyn Module> = owned.iter().map(AsRef::as_ref).collect();
        let installed = [BaseModule::NAME, WebModule::NAME, AuthTotpModule::NAME];
        let template = DatabaseTemplate::prepare(Self::TEMPLATE, async |pool: &sqlx::PgPool| {
            let registry = TestDatabase::registry_of(&modules, &installed);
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
            Self::create_demo(&mut environment).await;
            Authenticator::set_password(&mut environment, "admin", Self::ADMIN_PASSWORD)
                .await
                .unwrap();
            Authenticator::set_password(&mut environment, "demo", Self::DEMO_PASSWORD)
                .await
                .unwrap();
            let admin_domain = Domain::equal("login", json!("admin"));
            environment
                .search("res.users", &admin_domain, &SearchOptions::new())
                .await
                .unwrap()
                .write(&mut environment, FieldValues::new().with("lang", "es_PE"))
                .await
                .unwrap();
            environment.commit().await.unwrap();
        })
        .await;
        let database = TestDatabase::from_template(&template, name, &modules, &installed).await;
        let translations = Arc::new(TranslationCatalog::from_modules(&modules).unwrap());
        let directory = std::env::temp_dir().join(format!("crisol_{}", database.name()));
        let _ = std::fs::remove_dir_all(&directory);
        let state = ServerState {
            registry: RegistryHandle::new(database.registry.clone()),
            modules: Arc::new(owned.clone()),
            pool: database.pool.clone(),
            translations,
            permissions: PermissionEngine::new(),
            secure_cookie: false,
            attachment_store: Arc::new(DiskAttachmentStore::new(directory)),
            pdf_engine: None,
            max_upload_bytes: Self::MAX_UPLOAD,
            attempts: Arc::new(AttemptLimiter::new()),
            trusted_proxies: Arc::new(Vec::new()),
            statistics: Arc::new(RequestStatistics::default()),
            field_labels: Arc::new(FieldLabelCache::default()),
        };
        Self {
            client: ApiTestClient::new(CrisolServer::router(state, None)),
            database,
        }
    }

    async fn create_demo(environment: &mut Environment) {
        let mut groups = Vec::new();
        for group in ["base.group_user", "base.group_partner_manager"] {
            groups.push(environment.reference(group).await.unwrap());
        }
        let company = environment.reference("base.main_company").await.unwrap();
        environment
            .create(
                "res.users",
                vec![
                    FieldValues::new()
                        .with("name", "Demo")
                        .with("login", "demo")
                        .with("company_id", company)
                        .with("company_ids", FieldValue::Ids(vec![company]))
                        .with("group_ids", FieldValue::Ids(groups)),
                ],
            )
            .await
            .unwrap();
    }

    /// The id of the user who signs in as `login`.
    pub(crate) async fn user_id(&self, login: &str) -> i64 {
        let mut environment = self.database.environment().await;
        let domain = Domain::equal("login", json!(login));
        environment
            .search("res.users", &domain, &SearchOptions::new())
            .await
            .unwrap()
            .ids()[0]
    }

    /// Loads a data file into `base`, as if `base` declared it.
    pub(crate) async fn load_base_data(&self, path: &'static str, content: &'static str) {
        let mut environment = self.database.environment().await;
        DataFileLoader::load(
            &mut environment,
            BaseModule::NAME,
            &ModuleDataFile::new(path, content),
            &mut LoadedIdentifiers::new(),
        )
        .await
        .unwrap();
        environment.commit().await.unwrap();
    }

    /// The id of a record by external identifier (`base.user_admin`).
    pub(crate) async fn reference(&self, xml_id: &str) -> i64 {
        let mut environment = self.database.environment().await;
        environment.reference(xml_id).await.unwrap()
    }
}
