use crisol_core::BoxFuture;
use crisol_orm::{Environment, OrmError};
use crisol_security::{SessionObserver, SessionOpening, UserContextLoader};

use super::ConfigParameters;
use crate::models::BaseGroups;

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
        Ok(user.has_group(&BaseGroups::SYSTEM))
    }
}

impl SessionObserver for BaseUrlRecorder {
    fn opened<'a>(
        &'a self,
        environment: &'a mut Environment,
        opening: &'a SessionOpening<'a>,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::record(environment, opening.user_id, opening.base_url))
    }
}
