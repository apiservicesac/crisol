use crisol_core::typed::One2many;
use crisol_macros::{extend, methods};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use super::{TotpEnabled, TrustedDevice};
use crate::services::{TotpActivation, TotpLogin, TrustedDevices};

/// Two-factor authentication of users (Odoo's `res.users` in
/// `auth_totp`): the secret never leaves the server, the buttons of My
/// Preferences and of the user form, and the methods the login's second
/// step calls (the server's `SecondFactor` and `SecondFactorRoute`).
#[extend(model = "res.users")]
pub struct UserTotp {
    #[field(string = "TOTP Secret", sensitive, readonly)]
    pub totp_secret: Option<String>,
    #[field(string = "TOTP Last Counter", sensitive, readonly)]
    pub totp_last_counter: Option<i64>,
    #[field(
        string = "Two-factor authentication",
        compute = TotpEnabled,
        store,
        depends = ["totp_secret"]
    )]
    pub totp_enabled: bool,
    #[field(string = "Trusted Devices", inverse = "user_id")]
    pub totp_trusted_device_ids: One2many<TrustedDevice>,
}

#[methods]
impl UserTotp {
    /// Enable 2FA (My Preferences ▸ Security)
    #[api(write)]
    async fn action_totp_enable_wizard(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        TotpActivation::open_wizard(environment, &records, &arguments).await
    }

    /// Disable (the user's own, or anyone's for administrators)
    #[api(write)]
    async fn action_totp_disable(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        TotpActivation::disable(environment, &records, &arguments).await
    }

    /// The second factor the user gives at login: `totp` once enabled.
    #[api(private)]
    async fn mfa_type(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        let user_id = records.ids().first().copied().unwrap_or_default();
        Ok(match TotpLogin::secret(environment, user_id).await?.0 {
            Some(_) => Json::from(TotpLogin::KIND),
            None => Json::Null,
        })
    }

    /// `{"cookies"}` of the browser → whether its `td_id` cookie is a trusted device.
    #[api(private)]
    async fn mfa_trusted_device(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let user_id = records.ids().first().copied().unwrap_or_default();
        let key = arguments
            .get("cookies")
            .and_then(|cookies| cookies.get(TrustedDevices::COOKIE))
            .and_then(Json::as_str)
            .unwrap_or_default();
        Ok(Json::Bool(
            TrustedDevices::is_trusted(environment, user_id, key).await?,
        ))
    }

    /// Nothing to send for an authenticator app; `auth_totp_mail` emails its code.
    #[api(private)]
    async fn mfa_prepare(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (environment, records, arguments);
        Ok(Json::Bool(true))
    }

    /// `{"code", "ip"}` → `{"ok": true}` or `{"error"}`.
    #[api(private)]
    async fn mfa_check(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let user_id = records.ids().first().copied().unwrap_or_default();
        let code = arguments
            .get("code")
            .and_then(Json::as_str)
            .unwrap_or_default();
        let ip = arguments.get("ip").and_then(Json::as_str);
        TotpLogin::check(environment, user_id, code, ip).await
    }

    /// `{"name"}` → `{"key", "max_age"}` of a newly trusted browser.
    #[api(private)]
    async fn mfa_trust_device(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let user_id = records.ids().first().copied().unwrap_or_default();
        let name = arguments
            .get("name")
            .and_then(Json::as_str)
            .unwrap_or("Browser");
        TrustedDevices::trust(environment, user_id, name).await
    }
}
