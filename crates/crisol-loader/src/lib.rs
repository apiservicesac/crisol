//! Loads modules: declarative (XML-only) modules from an addons path, data
//! files with external identifiers, installation and view resolution.

mod data;
mod identifiers;
mod install;
mod loader_error;
mod odoo_import;
mod translations;
mod views;

pub use data::{
    CsvDataReader, DataFileLoader, DataValueConverter, DeclaredModelConverter, RecordOutcome,
};
pub use identifiers::{
    ExternalIdentifier, ExternalIdentifierRenamer, ExternalIdentifierStore, LoadedIdentifiers,
};
pub use install::{
    AddonsDirectory, DeclarativeModule, InstallReport, MigrationRunner, ModelReflector,
    ModuleInstaller, ModuleRecorder, OrphanCleaner,
};
pub use loader_error::LoaderError;
pub use odoo_import::{
    OdooDomain, OdooDomainTranslator, OdooPermission, OdooPermissionImporter, OdooPermissionReader,
    OdooPermissionSource, PermissionImportReport,
};
pub use translations::{
    CatalogLanguageLoader, ExportedRecord, LanguageInstaller, ModuleTranslations, PoEntry, PoFile,
    PoReader, PoReference, PoString, PoWriter, RecordTranslationWriter, TermDictionary,
    TermTranslationWriter, TranslationCatalog, TranslationExporter, TranslationFileChain,
    TranslationImporter, TranslationLookup, TranslationOverwrite,
};
pub use views::ViewArchService;
