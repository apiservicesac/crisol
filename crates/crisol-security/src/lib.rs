//! Authentication, sessions and the permission engine.

mod authentication;
mod grants;
mod models;
mod permissions;
mod security_error;
mod security_schema;
mod users;

pub(crate) use authentication::PasswordDigest;
pub use authentication::{
    ApiKeyAuthenticator, AttemptKind, AttemptLimiter, Authenticator, ClientDescription, DeviceType,
    SessionLoader, SessionObserver, SessionObservers, SessionOpening, SessionToken,
};
pub(crate) use grants::GrantCompiler;
pub(crate) use grants::GrantOperationFlag;
pub(crate) use grants::GrantValidator;
pub use grants::{
    GrantEffect, GrantLoader, GrantOrigin, GrantRow, GrantScope, GrantScopeKind, GrantVerdict,
    GrantedOperations,
};
pub use models::{FieldPermission, Grant, PermissionState, Session};
pub(crate) use permissions::AttachmentRule;
pub(crate) use permissions::DocumentRule;
pub(crate) use permissions::FieldAccessLoader;
pub(crate) use permissions::RelatedTarget;
pub use permissions::{
    AccessDecision, AccessExplanation, AccessReason, DomainPlaceholders, ModelPermissions,
    PermissionCache, PermissionCacheKey, PermissionEngine, PermissionExplainer, PermissionPolicy,
    PredicateAlgebra,
};
pub use security_error::SecurityError;
pub use security_schema::SecuritySchema;
pub(crate) use users::{GroupClosure, SubjectLoader};
pub use users::{PermissionSubject, UserContext, UserContextLoader};
