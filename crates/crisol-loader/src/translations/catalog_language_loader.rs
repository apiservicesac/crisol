use std::sync::Arc;

use crisol_core::{BoxFuture, CrisolError};
use crisol_orm::{Environment, LanguageLoader, OrmError};

use crate::{LanguageInstaller, TranslationCatalog, TranslationOverwrite};

/// Loads newly activated languages from the modules' translation files,
/// for the records the installed modules' data created.
pub struct CatalogLanguageLoader {
    catalog: Arc<TranslationCatalog>,
}

impl CatalogLanguageLoader {
    pub fn new(catalog: Arc<TranslationCatalog>) -> Self {
        Self { catalog }
    }
}

impl LanguageLoader for CatalogLanguageLoader {
    fn load<'a>(
        &'a self,
        environment: &'a mut Environment,
        codes: &'a [String],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            let modules = environment.registry().module_order().to_vec();
            LanguageInstaller::load_terms(
                environment,
                &self.catalog,
                &modules,
                codes,
                TranslationOverwrite::UpdatableRecords,
            )
            .await
            .map_err(|error| OrmError::from(CrisolError::Validation(error.to_string())))
        })
    }
}
