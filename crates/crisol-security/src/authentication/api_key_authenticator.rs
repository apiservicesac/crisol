use chrono::Utc;
use crisol_orm::Environment;

use crate::{Identities, SecurityError, SessionToken, UserContext};

pub struct ApiKeyAuthenticator;

impl ApiKeyAuthenticator {
    pub const INDEX_LENGTH: usize = 8;
    pub(crate) const API_SCOPE: &'static str = "rpc";

    pub async fn resolve(
        environment: &mut Environment,
        key: &str,
    ) -> Result<UserContext, SecurityError> {
        if key.len() <= Self::INDEX_LENGTH || !key.is_ascii() {
            return Err(SecurityError::NotAuthenticated);
        }
        let digest = SessionToken::from_value(key).digest();
        let provider = Identities::provider(environment)?;
        let holder = provider
            .api_key(environment, &key[..Self::INDEX_LENGTH], &digest)
            .await?
            .ok_or(SecurityError::NotAuthenticated)?;
        let expired = holder.expires_at.is_some_and(|moment| moment <= Utc::now());
        let scoped_elsewhere = holder
            .scope
            .as_deref()
            .is_some_and(|scope| !scope.is_empty() && scope != Self::API_SCOPE);
        if expired || scoped_elsewhere {
            return Err(SecurityError::NotAuthenticated);
        }
        provider.context(environment, holder.user_id).await
    }
}
