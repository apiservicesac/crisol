use crate::{PermissionSubject, UserContext};

/// A session resolved for a request: the user and their permission
/// subject, read together (`SessionLoader`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedSession {
    pub user: UserContext,
    pub subject: PermissionSubject,
}
