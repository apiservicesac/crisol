use crisol_macros::{extend, methods};
use crisol_module_auth_totp::services::TotpSecondFactor;
use crisol_module_base::models::User;
use crisol_orm::{Environment, NextMethod, OrmError, RecordSet};
use serde_json::Value as Json;

use crate::services::{TotpInvitations, TotpMailLogin, TotpMailPolicy};

#[extend(model = User::NAME)]
pub struct UserTotpMail {}

#[methods]
impl UserTotpMail {
    #[api(write)]
    async fn action_totp_invite(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        TotpInvitations::invite(environment, records.ids()).await
    }

    #[override_of("mfa_type")]
    async fn mfa_type(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
        next: NextMethod,
    ) -> Result<Json, OrmError> {
        let user_id = records.ids().first().copied().unwrap_or_default();
        let kind = next.call(environment, records, arguments).await?;
        if !kind.is_null() {
            return Ok(kind);
        }
        Ok(if TotpMailPolicy::requires(environment, user_id).await? {
            Json::from(TotpMailPolicy::KIND)
        } else {
            Json::Null
        })
    }

    #[override_of("mfa_prepare")]
    async fn mfa_prepare(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
        next: NextMethod,
    ) -> Result<Json, OrmError> {
        let user_id = records.ids().first().copied().unwrap_or_default();
        if Self::by_email(environment, &records).await? {
            return TotpMailLogin::send(environment, user_id, &arguments).await;
        }
        next.call(environment, records, arguments).await
    }

    #[override_of("mfa_check")]
    async fn mfa_check(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
        next: NextMethod,
    ) -> Result<Json, OrmError> {
        let user_id = records.ids().first().copied().unwrap_or_default();
        if Self::by_email(environment, &records).await? {
            let code = arguments
                .get("code")
                .and_then(Json::as_str)
                .unwrap_or_default();
            let ip = arguments.get("ip").and_then(Json::as_str);
            return TotpMailLogin::check(environment, user_id, code, ip).await;
        }
        next.call(environment, records, arguments).await
    }
}

impl UserTotpMail {
    async fn by_email(
        environment: &mut Environment,
        records: &RecordSet,
    ) -> Result<bool, OrmError> {
        let kind = records
            .call(
                environment,
                TotpSecondFactor::TYPE_METHOD,
                serde_json::json!({}),
            )
            .await?;
        Ok(kind.as_str() == Some(TotpMailPolicy::KIND))
    }
}
