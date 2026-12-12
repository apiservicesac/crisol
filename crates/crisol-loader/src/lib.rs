//! Loads modules: schema, data files, translations and migrations.

mod data;
mod identifiers;
mod install;
mod loader_error;
mod models;
mod permission_import;
mod translations;
mod views;

pub(crate) use data::CsvDataReader;
pub use data::DataFileLoader;
pub(crate) use data::DataValueConverter;
pub(crate) use data::DeclaredModelConverter;
pub(crate) use data::RecordOutcome;
pub(crate) use identifiers::ExternalIdentifierRenamer;
pub use identifiers::LoadedIdentifiers;
pub(crate) use install::MigrationRunner;
pub(crate) use install::ModuleRecorder;
pub use install::{
    AddonsDirectory, AppliedModules, DeclarativeModule, InstallReport, ModelReflector,
    ModuleChanges, ModuleInstaller, OrphanCleaner, PendingModules,
};
pub use loader_error::LoaderError;
pub use models::{
    InstalledModule, Language, ModuleCategory, ModuleDependency, ReflectedField, ReflectedModel,
    ReflectedSelection, View, ViewMode,
};
pub(crate) use models::{ViewModeComputer, ViewTypeComputer};
pub use permission_import::{
    AccessFileImporter, AccessFileKind, AccessFileReader, ImportedDomain, ImportedDomainTranslator,
    ImportedPermission, PermissionImportReport,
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
