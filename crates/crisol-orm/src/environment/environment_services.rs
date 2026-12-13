use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::Arc;

use crate::{AttachmentStore, LanguageLoader, MessageTranslator};

#[derive(Clone, Default)]
pub struct EnvironmentServices {
    pub attachment_store: Option<Arc<dyn AttachmentStore>>,
    pub translator: Option<Arc<dyn MessageTranslator>>,
    pub language_loader: Option<Arc<dyn LanguageLoader>>,
    services: HashMap<TypeId, Arc<dyn Any + Send + Sync>>,
}

impl EnvironmentServices {
    pub fn with_attachment_store(mut self, store: Arc<dyn AttachmentStore>) -> Self {
        self.attachment_store = Some(store);
        self
    }

    pub fn with_translator(mut self, translator: Arc<dyn MessageTranslator>) -> Self {
        self.translator = Some(translator);
        self
    }

    pub fn with_language_loader(mut self, loader: Arc<dyn LanguageLoader>) -> Self {
        self.language_loader = Some(loader);
        self
    }

    pub fn with_service<T: Any + Send + Sync>(mut self, service: T) -> Self {
        self.services.insert(TypeId::of::<T>(), Arc::new(service));
        self
    }

    pub fn service<T: Any>(&self) -> Option<&T> {
        self.services.get(&TypeId::of::<T>())?.downcast_ref::<T>()
    }
}
