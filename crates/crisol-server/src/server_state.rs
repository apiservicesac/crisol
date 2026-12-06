use std::sync::Arc;

use crisol_loader::TranslationCatalog;
use crisol_orm::{AttachmentStore, Module, RegistryHandle};
use crisol_security::PermissionEngine;
use sqlx::PgPool;

/// What every request shares: the registry, the pool, the translation files
/// and the attachment store.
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
    /// Largest file accepted by the upload endpoints, in bytes.
    pub max_upload_bytes: usize,
}
