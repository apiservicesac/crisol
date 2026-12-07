use std::sync::Arc;

use crisol_orm::{AttachmentStore, MessageTranslator, PdfEngine, RegistryHandle};
use crisol_security::PermissionEngine;
use sqlx::PgPool;

/// What workers share with the server of the same process: the database,
/// the registry (replaced when modules are installed), the compiled
/// permissions, the attachment store, the PDF engine and the translations
/// of messages.
#[derive(Clone)]
pub struct JobRuntime {
    pub pool: PgPool,
    pub registry: RegistryHandle,
    pub permissions: Arc<PermissionEngine>,
    pub attachment_store: Option<Arc<dyn AttachmentStore>>,
    pub pdf_engine: Option<Arc<dyn PdfEngine>>,
    pub translator: Option<Arc<dyn MessageTranslator>>,
}
