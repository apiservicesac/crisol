use crate::{PermissionSubject, UserContext};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedSession {
    pub user: UserContext,
    pub subject: PermissionSubject,
}
