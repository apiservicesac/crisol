use std::sync::Arc;

use crisol_loader::{CatalogLanguageLoader, TranslationCatalog};
use crisol_orm::{
    AttachmentStore, Environment, EnvironmentServices, Module, OrmError, PdfEngine, RegistryHandle,
};
use crisol_security::{AttemptLimiter, PermissionEngine};
use ipnet::IpNet;
use sqlx::PgPool;

use crate::{FieldLabelCache, RequestStatistics};

/// What every request shares: the registry, the pool, the translation files,
/// the attachment store and the PDF engine.
#[derive(Clone)]
pub struct ServerState {
    pub registry: RegistryHandle,
    /// Every module the binary offers, to install from the settings.
    pub modules: Arc<Vec<Arc<dyn Module>>>,
    pub pool: PgPool,
    /// The modules' `.po` files: server messages, and the terms loaded
    /// when a language is activated through the API.
    pub translations: Arc<TranslationCatalog>,
    /// Compiled permissions shared by every request.
    pub permissions: Arc<PermissionEngine>,
    /// Mark the session cookie `Secure` (behind HTTPS).
    pub secure_cookie: bool,
    /// Where attachment, binary and image contents live.
    pub attachment_store: Arc<dyn AttachmentStore>,
    /// What prints reports as PDF; without one they print as HTML only.
    pub pdf_engine: Option<Arc<dyn PdfEngine>>,
    /// Largest file accepted by the upload endpoints, in bytes.
    pub max_upload_bytes: usize,
    /// The sign-in limits (wrong passwords, reset links, second factor codes).
    pub attempts: Arc<AttemptLimiter>,
    /// Reverse proxies whose `X-Forwarded-*` headers are believed
    /// (`ForwardedHeaders`).
    pub trusted_proxies: Arc<Vec<IpNet>>,
    /// Statements run by the finished requests.
    pub statistics: Arc<RequestStatistics>,
    /// Field labels by model and language.
    pub field_labels: Arc<FieldLabelCache>,
}

impl ServerState {
    /// A transaction on the current registry with the services of a request.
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
