use crisol_core::Value;
use crisol_module_base::services::ConfigParameters;
use crisol_orm::{Environment, OrmError};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

/// The key of a user's email codes (Odoo's `_get_totp_mail_key`): an HMAC
/// of the database secret over the user's id, login and last login, so a
/// login spends every code sent before it.
pub struct MailCodeKey;

impl MailCodeKey {
    pub const USER_MODEL: &'static str = "res.users";
    pub const SECRET_PARAMETER: &'static str = "database.secret";
    pub const SCOPE: &'static str = "auth_totp_mail-code";
    pub const SECRET_BYTES: usize = 32;

    pub async fn of(environment: &mut Environment, user_id: i64) -> Result<Vec<u8>, OrmError> {
        let secret = Self::database_secret(environment).await?;
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Self::USER_MODEL, vec![user_id])
                    .read(environment, &["login", "login_date"])
                    .await
            })
            .await;
        let user = rows?.into_iter().next().unwrap_or_default();
        let login = user
            .get("login")
            .and_then(Value::as_text)
            .unwrap_or_default();
        let login_date = user
            .get("login_date")
            .map(|date| date.to_json().to_string())
            .unwrap_or_default();
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).map_err(|error| {
            OrmError::Core(crisol_core::CrisolError::Validation(error.to_string()))
        })?;
        mac.update(format!("{}:{user_id}:{login}:{login_date}", Self::SCOPE).as_bytes());
        Ok(mac.finalize().into_bytes().to_vec())
    }

    /// `database.secret`, created at first use (Odoo creates it with the database).
    async fn database_secret(environment: &mut Environment) -> Result<String, OrmError> {
        environment
            .as_superuser(async |environment| {
                if let Some(secret) =
                    ConfigParameters::get_str(environment, Self::SECRET_PARAMETER).await?
                {
                    return Ok(secret);
                }
                let mut bytes = [0u8; Self::SECRET_BYTES];
                getrandom::fill(&mut bytes).map_err(|error| {
                    OrmError::Core(crisol_core::CrisolError::Validation(error.to_string()))
                })?;
                let secret: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
                ConfigParameters::set_str(environment, Self::SECRET_PARAMETER, Some(&secret))
                    .await?;
                Ok(secret)
            })
            .await
    }
}
