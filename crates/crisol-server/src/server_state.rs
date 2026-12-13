use std::sync::Arc;

use crisol_hooks::{PdfEngine, PdfEngines};
use crisol_loader::{CatalogLanguageLoader, TranslationCatalog};
use crisol_orm::{
    AttachmentStore, Environment, EnvironmentServices, Module, OrmError, RegistryHandle,
};
use crisol_security::{AttemptLimiter, PermissionEngine};
use ipnet::IpNet;
use sqlx::PgPool;

use crate::{FieldLabelCache, RequestStatistics};

#[derive(Clone)]
pub struct ServerState {
    pub registry: RegistryHandle,
    pub modules: Arc<Vec<Arc<dyn Module>>>,
    pub pool: PgPool,
    pub translations: Arc<TranslationCatalog>,
    pub permissions: Arc<PermissionEngine>,
    pub secure_cookie: bool,
    pub attachment_store: Arc<dyn AttachmentStore>,
    pub pdf_engine: Option<Arc<dyn PdfEngine>>,
    pub max_upload_bytes: usize,
    pub attempts: Arc<AttemptLimiter>,
    pub trusted_proxies: Arc<Vec<IpNet>>,
    pub statistics: Arc<RequestStatistics>,
    pub field_labels: Arc<FieldLabelCache>,
}

impl ServerState {
    pub(crate) async fn begin_environment(&self) -> Result<Environment, OrmError> {
        Environment::begin_with(
            self.registry.current(),
            &self.pool,
            &self.environment_services(),
        )
        .await
    }

    fn environment_services(&self) -> EnvironmentServices {
        let services = EnvironmentServices::default()
            .with_attachment_store(self.attachment_store.clone())
            .with_translator(self.translations.clone())
            .with_language_loader(Arc::new(CatalogLanguageLoader::new(
                self.translations.clone(),
            )));
        match &self.pdf_engine {
            Some(engine) => PdfEngines::install(services, engine.clone()),
            None => services,
        }
    }
}
