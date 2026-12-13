use std::collections::HashMap;

use crisol_core::BoxFuture;
use crisol_module_base::models::User;
use crisol_orm::{Environment, OrmError};
use crisol_security::{ClientDescription, SecondFactorProvider};
use serde_json::{Value as Json, json};

pub struct TotpSecondFactor;

impl TotpSecondFactor {
    pub const TYPE_METHOD: &'static str = "mfa_type";
    pub const TRUSTED_DEVICE_METHOD: &'static str = "mfa_trusted_device";
    pub const PREPARE_METHOD: &'static str = "mfa_prepare";

    async fn due(
        environment: &mut Environment,
        user_id: i64,
        cookies: &HashMap<String, String>,
    ) -> Result<Option<String>, OrmError> {
        let kind = Self::call(environment, user_id, Self::TYPE_METHOD, json!({})).await?;
        let Some(kind) = kind.as_str().map(str::to_owned) else {
            return Ok(None);
        };
        let trusted = Self::call(
            environment,
            user_id,
            Self::TRUSTED_DEVICE_METHOD,
            json!({ "cookies": cookies }),
        )
        .await?;
        Ok((trusted != Json::Bool(true)).then_some(kind))
    }

    async fn prepare(
        environment: &mut Environment,
        user_id: i64,
        client: &ClientDescription,
    ) -> Result<Option<String>, OrmError> {
        let answer = Self::call(
            environment,
            user_id,
            Self::PREPARE_METHOD,
            json!({
                "ip": client.ip_address,
                "device": client.platform(),
                "browser": client.browser(),
            }),
        )
        .await?;
        Ok(answer
            .get("error")
            .and_then(Json::as_str)
            .map(str::to_owned))
    }

    async fn call(
        environment: &mut Environment,
        user_id: i64,
        method: &str,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        environment
            .browse(User::NAME, vec![user_id])
            .call(environment, method, arguments)
            .await
    }
}

impl SecondFactorProvider for TotpSecondFactor {
    fn due<'a>(
        &'a self,
        environment: &'a mut Environment,
        user_id: i64,
        cookies: &'a HashMap<String, String>,
    ) -> BoxFuture<'a, Result<Option<String>, OrmError>> {
        Box::pin(Self::due(environment, user_id, cookies))
    }

    fn prepare<'a>(
        &'a self,
        environment: &'a mut Environment,
        user_id: i64,
        client: &'a ClientDescription,
    ) -> BoxFuture<'a, Result<Option<String>, OrmError>> {
        Box::pin(Self::prepare(environment, user_id, client))
    }
}
