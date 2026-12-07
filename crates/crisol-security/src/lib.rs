//! Authentication, sessions and the permission engine (`docs/08-permissions.md`).

mod authentication;
mod grants;
mod permissions;
mod security_error;
mod security_schema;
mod users;

pub use authentication::{
    ApiKeyAuthenticator, AttemptKind, AttemptLimiter, Authenticator, ClientDescription,
    DeviceTracker, PasswordDigest, ResolvedSession, SessionLoader, SessionToken,
};
pub use grants::{GrantCompiler, GrantLoader, GrantRow, GrantValidator, GrantVerdict};
pub use permissions::{
    AccessExplanation, AttachmentRule, DocumentRule, DomainPlaceholders, FieldAccessLoader,
    ModelPermissions, PermissionCache, PermissionEngine, PermissionExplainer, PermissionPolicy,
    PredicateAlgebra, RelatedTarget,
};
pub use security_error::SecurityError;
pub use security_schema::SecuritySchema;
pub use users::{PermissionSubject, SubjectLoader, UserContext, UserContextLoader};
