use crisol_core::typed::One2many;
use crisol_macros::{extend, methods};
use crisol_module_base::models::User;
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use super::{TotpEnabled, TrustedDevice};
use crate::services::{TotpActivation, TotpLogin, TrustedDevices};

#[extend(model = User::NAME)]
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
    #[api(write)]
    async fn action_totp_enable_wizard(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        TotpActivation::open_wizard(environment, &records, &arguments).await
    }

    #[api(write)]
    async fn action_totp_disable(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        TotpActivation::disable(environment, &records, &arguments).await
    }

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

    #[api(private)]
    async fn mfa_prepare(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (environment, records, arguments);
        Ok(Json::Bool(true))
    }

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
