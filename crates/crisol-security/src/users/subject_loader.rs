use std::sync::Arc;

use chrono::Utc;
use crisol_orm::Environment;

use crate::{Identities, PermissionSubject, SecurityError, UserContext};

pub(crate) struct SubjectLoader;

impl SubjectLoader {
    pub(crate) async fn load(
        environment: &mut Environment,
        user: &UserContext,
    ) -> Result<PermissionSubject, SecurityError> {
        let today = Utc::now().date_naive();
        let membership = Identities::provider(environment)?
            .membership(environment, user.user_id)
            .await?;
        Ok(PermissionSubject {
            user: Arc::new(UserContext {
                group_ids: membership.group_ids,
                ..user.clone()
            }),
            partner_id: membership.partner_id,
            today,
            generation: membership.generation,
        })
    }
}
