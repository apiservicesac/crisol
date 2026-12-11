use std::sync::Arc;

use crisol_core::{CodeTerm, ModuleManifest};

use super::{ModuleDataFile, ModuleMigration, ModuleTranslationFile};
use crate::RegistryBuilder;

pub trait Module: Send + Sync {
    fn manifest(&self) -> ModuleManifest;

    fn register(&self, registry: &mut RegistryBuilder);

    fn data_files(&self) -> Vec<ModuleDataFile> {
        Vec::new()
    }

    fn renamed_identifiers(&self) -> Vec<ModuleDataFile> {
        Vec::new()
    }

    fn migrations(&self) -> Vec<Arc<dyn ModuleMigration>> {
        Vec::new()
    }

    fn translation_files(&self) -> Vec<ModuleTranslationFile> {
        Vec::new()
    }

    fn code_terms(&self) -> Vec<CodeTerm> {
        Vec::new()
    }
}
