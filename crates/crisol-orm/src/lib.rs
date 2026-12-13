//! Crisol ORM: registry, inheritance chains and set-based SQL execution.

// The model macro names this crate by its public path.
extern crate self as crisol_orm;

mod access;
mod attachments;
mod environment;
mod error;
mod external_identifiers;
mod method;
mod module;
mod pdf;
mod records;
mod registry;
mod route;
mod schema;
pub mod sql;

pub use access::{
    AccessPolicy, AccessRule, FieldAccess, FieldAccessLevel, NamedPermission, Operation,
    OperationName,
};
pub(crate) use attachments::FieldAttachments;
pub use attachments::{
    Attachment, AttachmentExtension, AttachmentExtensions, AttachmentGarbageCollector,
    AttachmentKind, AttachmentStore, DiskAttachmentStore, StoredContent,
};
pub use environment::{
    Environment, EnvironmentContext, EnvironmentServices, LanguageLoader, MessageTranslator,
    SearchOptions,
};
pub use error::OrmError;
pub use external_identifiers::{ExternalIdentifierRecord, ExternalIdentifierStore};
pub use method::{
    ComputeArguments, MethodChain, MethodDefinition, MethodExposure, MethodHandler, NextMethod,
};
pub use module::{Module, ModuleDataFile, ModuleMigration, ModuleState, ModuleTranslationFile};
pub use pdf::{PdfDocument, PdfEngine, PdfPaper};
pub use records::{GroupRow, HtmlSanitizer, RecordSet, SelectionResolver, TransientVacuum};
pub use registry::{
    ChangeObserver, DefaultsProvider, JobHandler, JobRun, ModelSchema, PrecisionProvider,
    RecordObserver, Registry, RegistryBuilder, RegistryHandle, ViewProcessor, ViewType,
};
pub use route::{
    ModuleRoute, RouteAccess, RouteAnswer, RouteAttemptKey, RouteAttemptLimit, RouteContract,
    RouteCookie, RouteFile, RouteMatch, RouteMethod, RoutePath, RouteRequest, RouteResponse,
};
pub use schema::{SchemaReport, SchemaSynchronizer};

pub(crate) use method::MethodLink;
pub(crate) use registry::{AggregateTrigger, DependencyPath, RelatedTrigger};
