use crisol_core::typed::Many2one;
use crisol_macros::{methods, model};
use crisol_module_base::models::{FormOnlyValue, User};
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use crate::services::TotpActivation;

/// `auth_totp.wizard`: the Two-Factor Authentication Activation dialog: the
/// QR code (and the key, for apps that cannot scan) of a new secret, and the
/// code the app shows, which enables it.
#[model(
    name = "auth_totp.wizard",
    description = "2-Factor Setup Wizard",
    transient
)]
pub struct TotpWizard {
    pub id: i64,
    #[field(required, readonly, on_delete = "cascade")]
    pub user_id: Many2one<User>,
    #[field(required, readonly)]
    pub secret: String,
    #[field(compute = "compute_url", depends = ["user_id", "secret"])]
    pub url: Option<String>,
    #[field(string = "QR Code", compute = "compute_qrcode", depends = ["user_id", "secret"])]
    pub qrcode: Option<String>,
    #[field(
        string = "Verification Code",
        help = "The code the authenticator app shows, sent with the button and never stored",
        compute = FormOnlyValue,
        inverse = FormOnlyValue,
        depends = ["id"]
    )]
    pub code: Option<String>,
}

#[methods]
impl TotpWizard {
    /// Enable Two-Factor Authentication: checks the code against the new
    /// secret (`{"code"}`) and enables it.
    #[api(write)]
    async fn enable(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        TotpActivation::enable(environment, &records, &arguments).await
    }

    /// The `otpauth://` URL of the secret, for the user's login.
    #[api(private)]
    async fn compute_url(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let mut answer = Vec::new();
        for row in ComputeArguments::records(&arguments).to_vec() {
            answer.push(
                TotpActivation::url(environment, &row)
                    .await?
                    .map_or(Json::Bool(false), Json::String),
            );
        }
        Ok(Json::Array(answer))
    }

    /// The QR code of that URL, an SVG `data:` URL.
    #[api(private)]
    async fn compute_qrcode(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let mut answer = Vec::new();
        for row in ComputeArguments::records(&arguments).to_vec() {
            let url = TotpActivation::url(environment, &row).await?;
            answer.push(
                url.and_then(|url| crate::services::TotpProvisioning::qr_code(&url))
                    .map_or(Json::Bool(false), Json::String),
            );
        }
        Ok(Json::Array(answer))
    }
}
