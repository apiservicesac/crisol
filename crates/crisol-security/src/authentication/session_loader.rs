use std::sync::Arc;

use chrono::Utc;
use crisol_orm::Environment;

use crate::{
    Identities, PermissionSubject, SecurityError, SessionQuery, SessionToken, UserContext,
};

pub struct SessionLoader;

impl SessionLoader {
    pub async fn load(
        environment: &mut Environment,
        token: &SessionToken,
    ) -> Result<PermissionSubject, SecurityError> {
        let found = Identities::provider(environment)?
            .session_identity(environment, &SessionQuery::new(token))
            .await?
            .ok_or(SecurityError::NotAuthenticated)?;
        Ok(PermissionSubject {
            user: Arc::new(UserContext {
                session_id: Some(found.session_id),
                ..found.identity.user
            }),
            partner_id: found.identity.partner_id,
            today: Utc::now().date_naive(),
            generation: found.generation,
        })
    }
}
