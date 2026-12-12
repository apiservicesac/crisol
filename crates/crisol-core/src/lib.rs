//! Crisol core: model metadata, values, domains and the module graph.

pub mod access;
pub mod domain;
pub mod error;
pub mod field;
pub mod format;
pub mod future;
pub mod i18n;
pub mod model;
pub mod module;
pub mod query;
pub mod typed;
pub mod value;

pub use access::{BaseGroups, GroupExpression};
pub use domain::{Domain, DomainCondition, DomainOperator, DomainParser, StoredDomain};
pub use error::{CrisolError, UserMessage};
pub use field::{
    AggregateDefinition, AggregateFunction, ComputeSource, DynamicDefault, FieldComputation,
    FieldComputer, FieldConfidentiality, FieldDefault, FieldDefinition, FieldDigits, FieldIndex,
    FieldInverse, FieldKind, FieldPath, FieldSearch, FieldTranslation, InverseSource, OnDelete,
    RelatedField, SelectionOption, SettingsParameters,
};
pub use format::ServerDateFormat;
pub use future::BoxFuture;
pub use i18n::LanguageChain;
pub use model::{
    CheckConstraint, ConstraintDefinition, Delegation, ModelConstraint, ModelDefinition,
    ModelExtension, OnchangeMethod,
};
pub use module::{CodeTerm, ExternalIdentifier, ModuleGraph, ModuleManifest, ModuleVersion};
pub use query::{DateGranularity, GroupBy, NullsPosition, Order, OrderDirection, OrderTerm};
pub use typed::{
    Binary, ContentHash, FromFieldValue, Html, Image, Many2many, Many2one, ModelName, One2many,
    TypedModel,
};
pub use value::{FieldValues, Value};
