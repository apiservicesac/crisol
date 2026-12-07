use crisol_core::{BaseGroups, BoxFuture};
use crisol_orm::{Environment, OrmError, SignInObserver};

use crisol_security::UserContextLoader;

use super::ConfigParameters;

/// Saves the address administrators reach the server at as `web.base.url`
/// when they sign in, as Odoo does, unless `web.base.url.freeze` is set:
/// the links of emails (signup, notifications) are built from it.
pub struct BaseUrlRecorder;

impl BaseUrlRecorder {
    async fn record(
        environment: &mut Environment,
        user_id: i64,
        base_url: Option<&str>,
    ) -> Result<(), OrmError> {
        let Some(url) = base_url else {
            return Ok(());
        };
        if !Self::is_administrator(environment, user_id).await? {
            return Ok(());
        }
        let frozen = ConfigParameters::get_bool(environment, ConfigParameters::BASE_URL_FREEZE)
            .await?
            .unwrap_or(false);
        if frozen {
            return Ok(());
        }
        ConfigParameters::set_str(environment, ConfigParameters::BASE_URL, Some(url)).await
    }

    async fn is_administrator(
        environment: &mut Environment,
        user_id: i64,
    ) -> Result<bool, OrmError> {
        let user = UserContextLoader::load(environment, user_id).await?;
        Ok(user.has_group(BaseGroups::SYSTEM))
    }
}

impl SignInObserver for BaseUrlRecorder {
    fn signed_in<'a>(
        &'a self,
        environment: &'a mut Environment,
        user_id: i64,
        base_url: Option<&'a str>,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::record(environment, user_id, base_url))
    }
}
