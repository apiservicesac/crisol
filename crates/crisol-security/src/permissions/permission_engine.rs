use std::sync::Arc;

use crisol_orm::Environment;

use crate::{
    PermissionCache, PermissionPolicy, PermissionSubject, SecurityError, SubjectLoader, UserContext,
};

#[derive(Debug, Default)]
pub struct PermissionEngine {
    pub cache: PermissionCache,
}

impl PermissionEngine {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn policy_of(self: &Arc<Self>, subject: PermissionSubject) -> Arc<PermissionPolicy> {
        Arc::new(PermissionPolicy::new(self.clone(), subject))
    }

    pub async fn policy(
        self: &Arc<Self>,
        environment: &mut Environment,
        user: &UserContext,
    ) -> Result<Arc<PermissionPolicy>, SecurityError> {
        let subject = SubjectLoader::load(environment, user).await?;
        Ok(Arc::new(PermissionPolicy::new(self.clone(), subject)))
    }
}
