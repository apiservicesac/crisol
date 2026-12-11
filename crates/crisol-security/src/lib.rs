//! Authentication, sessions and the permission engine (`docs/08-permissions.md`).

mod authentication;
mod grants;
mod permissions;
mod security_error;
mod security_schema;
mod users;

pub(crate) use authentication::PasswordDigest;
pub use authentication::{
    ApiKeyAuthenticator, AttemptKind, AttemptLimiter, Authenticator, ClientDescription,
    DeviceTracker, ResolvedSession, SessionLoader, SessionToken,
};
pub(crate) use grants::GrantCompiler;
pub(crate) use grants::GrantValidator;
pub use grants::{GrantLoader, GrantRow, GrantVerdict};
pub(crate) use permissions::AttachmentRule;
pub(crate) use permissions::DocumentRule;
pub(crate) use permissions::FieldAccessLoader;
pub(crate) use permissions::RelatedTarget;
pub use permissions::{
    AccessExplanation, DomainPlaceholders, ModelPermissions, PermissionCache, PermissionEngine,
    PermissionExplainer, PermissionPolicy, PredicateAlgebra,
};
pub use security_error::SecurityError;
pub use security_schema::SecuritySchema;
pub(crate) use users::SubjectLoader;
pub use users::{PermissionSubject, UserContext, UserContextLoader};
