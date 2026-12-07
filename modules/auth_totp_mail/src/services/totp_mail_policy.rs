use crisol_module_base::services::ConfigParameters;
use crisol_orm::{Environment, OrmError};
use crisol_security::UserContextLoader;

/// Who must give a second factor even without an authenticator app
/// (`auth_totp.policy`): employees (internal users) or every user, who then
/// get a code by email (Odoo's `totp_mail`).
pub struct TotpMailPolicy;

impl TotpMailPolicy {
    pub const PARAMETER: &'static str = "auth_totp.policy";
    pub const EMPLOYEES: &'static str = "employee_required";
    pub const ALL_USERS: &'static str = "all_required";
    pub const INTERNAL_GROUP: &'static str = "base.group_user";
    pub const KIND: &'static str = "totp_mail";

    pub async fn requires(environment: &mut Environment, user_id: i64) -> Result<bool, OrmError> {
        let policy = ConfigParameters::get_str(environment, Self::PARAMETER).await?;
        match policy.as_deref() {
            Some(Self::ALL_USERS) => Ok(true),
            Some(Self::EMPLOYEES) => {
                let context = environment
                    .as_superuser(async |environment| {
                        UserContextLoader::load(environment, user_id).await
                    })
                    .await;
                Ok(context.is_ok_and(|context| context.has_group(Self::INTERNAL_GROUP)))
            }
            _ => Ok(false),
        }
    }
}
