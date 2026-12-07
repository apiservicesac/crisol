use crisol_module_base::services::ConfigParameters;
use crisol_orm::{Environment, OrmError};

/// The link of a signup token: the web client's page that sets a password,
/// under the server's address (`web.base.url`, saved when an administrator
/// logs in, as Odoo does).
pub struct SignupUrl;

impl SignupUrl {
    pub const PAGE: &'static str = "/reset-password";

    pub async fn of(environment: &mut Environment, token: &str) -> Result<String, OrmError> {
        let base = ConfigParameters::base_url(environment).await?;
        Ok(format!("{base}{}?token={token}", Self::PAGE))
    }
}
