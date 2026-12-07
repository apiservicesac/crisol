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

pub use access::{
    AccessFuture, AccessPolicy, AccessRule, FieldAccess, FieldAccessLevel, Operation,
};
pub use attachment::{
    AttachmentFuture, AttachmentGarbageCollector, AttachmentStore, ContentHash,
    DiskAttachmentStore, FieldAttachments, ImageProcessor, MimeSniffer, StoredContent,
};
pub use environment::{Environment, MessageTranslator, SearchOptions};
pub use error::OrmError;
pub use method::{
    ComputeArguments, MethodChain, MethodDefinition, MethodExposure, MethodFuture, MethodHandler,
    MethodLink, NextMethod,
};
pub use module::{Module, ModuleDataFile, ModuleTranslationFile};
pub use pdf::{PdfDocument, PdfEngine, PdfFuture, PdfPaper};
pub use records::{
    DateGranularity, GroupRow, HtmlSanitizer, RecordSet, SecretRedactor, SelectionResolver,
    TransientVacuum,
};
pub use registry::{
    AggregateTrigger, ChangeFuture, ChangeObserver, DefaultsFuture, DefaultsProvider,
    DependencyPath, JobFuture, JobHandler, JobRun, ModelSchema, RecordObserver, Registry,
    RegistryBuilder, RegistryHandle, RelatedTrigger,
};
pub use schema::{SchemaReport, SchemaSynchronizer};
