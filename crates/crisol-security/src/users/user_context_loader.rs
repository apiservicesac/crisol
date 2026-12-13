use crisol_orm::Environment;

use crate::{Identities, SecurityError, UserContext};

pub struct UserContextLoader;

impl UserContextLoader {
    pub async fn load(
        environment: &mut Environment,
        user_id: i64,
    ) -> Result<UserContext, SecurityError> {
        Identities::provider(environment)?
            .context(environment, user_id)
            .await
    }
}
