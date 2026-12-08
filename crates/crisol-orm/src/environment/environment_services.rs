use std::sync::Arc;

use crate::{AttachmentStore, LanguageLoader, MessageTranslator, PdfEngine};

/// The services a process gives every environment it begins: where file
/// contents live, what prints PDF, what translates server messages and
/// what loads the terms of languages turned on. The
/// server and the job workers build one each and begin environments with
/// `Environment::begin_with`, so no environment misses one of them.
#[derive(Clone, Default)]
pub struct EnvironmentServices {
    /// Where binary and image fields keep their content.
    pub attachment_store: Option<Arc<dyn AttachmentStore>>,
    /// What turns reports into PDF; without one, reports print as HTML only.
    pub pdf_engine: Option<Arc<dyn PdfEngine>>,
    /// Translates the messages modules write, see `MessageTranslator`.
    pub translator: Option<Arc<dyn MessageTranslator>>,
    /// What loads the terms of languages turned on.
    pub language_loader: Option<Arc<dyn LanguageLoader>>,
}

impl EnvironmentServices {
    pub fn with_attachment_store(mut self, store: Arc<dyn AttachmentStore>) -> Self {
        self.attachment_store = Some(store);
        self
    }

    pub fn with_pdf_engine(mut self, engine: Arc<dyn PdfEngine>) -> Self {
        self.pdf_engine = Some(engine);
        self
    }

    pub fn with_translator(mut self, translator: Arc<dyn MessageTranslator>) -> Self {
        self.translator = Some(translator);
        self
    }
}
