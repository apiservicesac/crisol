//! Authentication, sessions and the permission engine.

mod authentication;
mod grants;
mod identity;
mod models;
mod permissions;
mod security_error;
mod security_schema;
mod users;

pub(crate) use authentication::PasswordDigest;
pub use authentication::{
    ApiKeyAuthenticator, AttemptKind, AttemptLimiter, Authenticator, ClientDescription, DeviceType,
    SecondFactorProvider, SecondFactors, SessionLoader, SessionObserver, SessionObservers,
    SessionOpening, SessionQuery, SessionToken,
};
pub(crate) use grants::GrantCompiler;
pub(crate) use grants::GrantOperationFlag;
pub(crate) use grants::GrantValidator;
pub use grants::{
    GrantEffect, GrantLoader, GrantOrigin, GrantRow, GrantScope, GrantScopeKind, GrantVerdict,
    GrantedOperations,
};
pub use identity::{
    ApiKeyHolder, Identities, IdentityProvider, Membership, SessionIdentity, StoredCredentials,
};
pub use models::{FieldPermission, Grant, PermissionState, Session};
pub(crate) use permissions::FieldAccessLoader;
pub(crate) use permissions::RelatedTarget;
pub use permissions::{
    AccessDecision, AccessExplanation, AccessReason, DocumentRule, DomainPlaceholders,
    ModelPermissions, PermissionCache, PermissionCacheKey, PermissionEngine, PermissionExplainer,
    PermissionGeneration, PermissionPolicy, PredicateAlgebra, RuleExtension, RuleExtensions,
};
pub use security_error::SecurityError;
pub use security_schema::SecuritySchema;
pub(crate) use users::SubjectLoader;
pub use users::{
    Capabilities, Capability, Identity, PermissionSubject, SessionInfoProvider,
    SessionInfoProviders, UserContext, UserContextLoader,
};
