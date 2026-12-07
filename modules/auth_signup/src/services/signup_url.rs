use crisol_module_base::services::ConfigParameters;
use crisol_orm::{Environment, OrmError};

/// The link of a signup token: the web client's page that sets a password,
/// under the server's address (`web.base.url`, saved when an administrator
/// logs in, as Odoo does).
pub struct SignupUrl;

impl SignupUrl {
    pub const BASE_URL_PARAMETER: &'static str = "web.base.url";
    pub const DEFAULT_BASE_URL: &'static str = "http://localhost:8090";
    pub const PAGE: &'static str = "/reset-password";

    pub async fn of(environment: &mut Environment, token: &str) -> Result<String, OrmError> {
        let base = ConfigParameters::get_str(environment, Self::BASE_URL_PARAMETER)
            .await?
            .unwrap_or_else(|| Self::DEFAULT_BASE_URL.to_owned());
        Ok(format!(
            "{}{}?token={token}",
            base.trim_end_matches('/'),
            Self::PAGE
        ))
    }
}
