use std::sync::Arc;

use crisol_loader::{CatalogLanguageLoader, TranslationCatalog};
use crisol_orm::{
    AttachmentStore, Environment, EnvironmentServices, Module, OrmError, PdfEngine, RegistryHandle,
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
        EnvironmentServices {
            attachment_store: Some(self.attachment_store.clone()),
            pdf_engine: self.pdf_engine.clone(),
            translator: Some(self.translations.clone()),
            language_loader: Some(Arc::new(CatalogLanguageLoader::new(
                self.translations.clone(),
            ))),
        }
    }
}
