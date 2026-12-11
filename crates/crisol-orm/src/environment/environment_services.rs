use std::sync::Arc;

use crate::{AttachmentStore, LanguageLoader, MessageTranslator, PdfEngine};

#[derive(Clone, Default)]
pub struct EnvironmentServices {
    pub attachment_store: Option<Arc<dyn AttachmentStore>>,
    pub pdf_engine: Option<Arc<dyn PdfEngine>>,
    pub translator: Option<Arc<dyn MessageTranslator>>,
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
