use crisol_macros::{extend, methods};
use crisol_orm::{Environment, NextMethod, OrmError, RecordSet};
use serde_json::Value as Json;

use crate::services::{TotpInvitations, TotpMailLogin, TotpMailPolicy};

/// The second factor by email of the users a policy requires it of, when
/// they have no authenticator app (Odoo's `res.users` in `auth_totp_mail`),
/// and the invitation to use 2FA.
#[extend(model = "res.users")]
pub struct UserTotpMail {}

#[methods]
impl UserTotpMail {
    /// Invite to use 2FA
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
            .call(environment, "mfa_type", serde_json::json!({}))
            .await?;
        Ok(kind.as_str() == Some(TotpMailPolicy::KIND))
    }
}
