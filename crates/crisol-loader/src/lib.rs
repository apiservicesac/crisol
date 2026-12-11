//! Loads modules: declarative (XML-only) modules from an addons path, data
//! files with external identifiers, installation and view resolution.

mod data;
mod identifiers;
mod install;
mod loader_error;
mod odoo_import;
mod translations;
mod views;

pub(crate) use data::CsvDataReader;
pub use data::DataFileLoader;
pub(crate) use data::DataValueConverter;
pub(crate) use data::DeclaredModelConverter;
pub(crate) use data::RecordOutcome;
pub(crate) use identifiers::ExternalIdentifierRenamer;
pub use identifiers::{ExternalIdentifier, ExternalIdentifierStore, LoadedIdentifiers};
pub(crate) use install::MigrationRunner;
pub(crate) use install::ModuleRecorder;
pub use install::{
    AddonsDirectory, DeclarativeModule, InstallReport, ModelReflector, ModuleInstaller,
    OrphanCleaner,
};
pub use loader_error::LoaderError;
pub use odoo_import::{
    OdooDomain, OdooDomainTranslator, OdooPermission, OdooPermissionImporter, OdooPermissionReader,
    OdooPermissionSource, PermissionImportReport,
};
pub(crate) use translations::ExportedRecord;
pub(crate) use translations::PoString;
pub(crate) use translations::RecordTranslationWriter;
pub(crate) use translations::TermDictionary;
pub(crate) use translations::TermTranslationWriter;
pub(crate) use translations::TranslationImporter;
pub(crate) use translations::TranslationLookup;
pub use translations::{
    CatalogLanguageLoader, LanguageInstaller, ModuleTranslations, PoEntry, PoFile, PoReader,
    PoReference, PoWriter, TranslationCatalog, TranslationExporter, TranslationFileChain,
    TranslationOverwrite,
};
pub use views::ViewArchService;
