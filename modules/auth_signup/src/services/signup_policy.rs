use crisol_module_base::services::ConfigParameters;
use crisol_orm::{Environment, OrmError};

pub struct SignupPolicy;

impl SignupPolicy {
    pub const RESET_PASSWORD_PARAMETER: &'static str = "auth_signup.reset_password";
    pub const INVITATION_SCOPE_PARAMETER: &'static str = "auth_signup.invitation_scope";
    pub const ON_INVITATION: &'static str = "b2b";
    pub const FREE_SIGNUP: &'static str = "b2c";

    pub async fn reset_allowed(environment: &mut Environment) -> Result<bool, OrmError> {
        Ok(
            ConfigParameters::get_bool(environment, Self::RESET_PASSWORD_PARAMETER)
                .await?
                .unwrap_or(true),
        )
    }

    pub async fn free_signup(environment: &mut Environment) -> Result<bool, OrmError> {
        Ok(
            ConfigParameters::get_str(environment, Self::INVITATION_SCOPE_PARAMETER)
                .await?
                .as_deref()
                == Some(Self::FREE_SIGNUP),
        )
    }
}
