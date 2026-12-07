use std::sync::Arc;

use crate::{AttachmentStore, LanguageLoader, MessageTranslator, PdfEngine};

/// The services a process gives every environment it begins: where file
/// contents live, what prints PDF, what translates server messages and
/// what loads the terms of languages turned on. The
/// server and the job workers build one each and begin environments with
/// `Environment::begin_with`, so no environment misses one of them.
#[derive(Clone, Default)]
pub struct EnvironmentServices {
    pub attachment_store: Option<Arc<dyn AttachmentStore>>,
    pub pdf_engine: Option<Arc<dyn PdfEngine>>,
    pub translator: Option<Arc<dyn MessageTranslator>>,
    pub language_loader: Option<Arc<dyn LanguageLoader>>,
}
