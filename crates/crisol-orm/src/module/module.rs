use crisol_core::{CodeTerm, ModuleManifest};

use super::{ModuleDataFile, ModuleTranslationFile};
use crate::RegistryBuilder;

/// A Crisol module compiled into the binary: it declares its manifest and
/// registers models, extensions, methods and overrides.
pub trait Module: Send + Sync {
    fn manifest(&self) -> ModuleManifest;

    fn register(&self, registry: &mut RegistryBuilder);

    /// Data files (views, records) in load order. Compiled modules embed them with `include_str!`.
    fn data_files(&self) -> Vec<ModuleDataFile> {
        Vec::new()
    }

    /// CSV files (`old_id,new_id`, full `module.name` identifiers) of the
    /// external identifiers the module renamed. Before any data file loads,
    /// each old identifier still in the database takes its new name and keeps
    /// its record, as Odoo's pre-migration `rename_xmlid` does, so the
    /// records linked to it survive the update.
    fn renamed_identifiers(&self) -> Vec<ModuleDataFile> {
        Vec::new()
    }

    /// The `.po` files of `i18n/` and `i18n_extra/`, one per language, and the
    /// `i18n/<module>.pot` template. Compiled modules embed them with `include_str!`.
    fn translation_files(&self) -> Vec<ModuleTranslationFile> {
        Vec::new()
    }

    /// The messages its code raises (constraint errors), exported as `code:`
    /// entries of its translations and translated for the user at runtime.
    fn code_terms(&self) -> Vec<CodeTerm> {
        Vec::new()
    }
}
