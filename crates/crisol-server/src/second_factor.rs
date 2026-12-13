use axum::http::HeaderMap;
use crisol_orm::Environment;
use crisol_security::{SecondFactors, UserContextLoader};

use crate::ApiError;
use crate::http::{RequestClient, RequestCookies};

pub(crate) struct SecondFactor;

impl SecondFactor {
    pub(crate) async fn speak_language_of(
        environment: &mut Environment,
        user_id: i64,
    ) -> Result<(), ApiError> {
        let user = UserContextLoader::load(environment, user_id).await?;
        environment.context_mut().set_language(&user.language);
        Ok(())
    }

    pub(crate) async fn required(
        environment: &mut Environment,
        user_id: i64,
        headers: &HeaderMap,
    ) -> Result<Option<String>, ApiError> {
        let Some(provider) = SecondFactors::provider(environment.registry()) else {
            return Ok(None);
        };
        let cookies = RequestCookies::of(headers);
        Ok(provider.due(environment, user_id, &cookies).await?)
    }

    pub(crate) async fn prepare(
        environment: &mut Environment,
        user_id: i64,
        headers: &HeaderMap,
    ) -> Result<Option<String>, ApiError> {
        let Some(provider) = SecondFactors::provider(environment.registry()) else {
            return Ok(None);
        };
        let client = RequestClient::describe(headers);
        Ok(provider.prepare(environment, user_id, &client).await?)
    }
}
