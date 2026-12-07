//! Crisol ORM: registry, inheritance chains and set-based SQL execution.

pub mod access;
pub mod attachment;
pub mod environment;
pub mod error;
pub mod method;
pub mod module;
pub mod pdf;
pub mod records;
pub mod registry;
pub mod schema;
pub mod sql;

pub use access::{AccessPolicy, AccessRule, FieldAccess, FieldAccessLevel, Operation};
pub use attachment::{
    AttachmentGarbageCollector, AttachmentStore, DiskAttachmentStore, FieldAttachments,
    StoredContent,
};
pub use environment::{
    Environment, EnvironmentServices, LanguageLoader, MessageTranslator, SearchOptions,
};
pub use error::OrmError;
pub use method::{
    ComputeArguments, MethodChain, MethodDefinition, MethodExposure, MethodHandler, MethodLink,
    NextMethod,
};
pub use module::{Module, ModuleDataFile, ModuleTranslationFile};
pub use pdf::{PdfDocument, PdfEngine, PdfPaper};
pub use records::{
    DateGranularity, GroupRow, HtmlSanitizer, RecordSet, SecretRedactor, SelectionResolver,
    TransientVacuum,
};
pub use registry::{
    AggregateTrigger, ChangeObserver, DefaultsProvider, DependencyPath, JobHandler, JobRun,
    ModelSchema, RecordObserver, Registry, RegistryBuilder, RegistryHandle, RelatedTrigger,
    SignInObserver, ViewProcessor,
};
pub use schema::{SchemaReport, SchemaSynchronizer};
