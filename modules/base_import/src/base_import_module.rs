use crisol_core::CodeTerm;
use crisol_macros::module;
use crisol_orm::{Module, RegistryBuilder};

use crate::models::ImportWizard;
use crate::services::{ImportConverter, ImportFile};

pub struct BaseImportModule;

#[module(manifest = "manifest.toml")]
impl Module for BaseImportModule {
    fn register(&self, registry: &mut RegistryBuilder) {
        registry.model(ImportWizard::definition());
        ImportWizard::register_methods(registry);
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        let mut terms = ImportFile::MESSAGES.to_vec();
        terms.extend(ImportConverter::MESSAGES);
        terms
    }
}
