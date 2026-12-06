use crisol_core::Value;
use crisol_orm::{Environment, OrmError};

/// The contact of the environment's user, Odoo's `env.user.partner_id`.
pub struct CurrentPartner;

impl CurrentPartner {
    pub const USER_MODEL: &'static str = "res.users";

    /// None without a user (the superuser of installs and commands).
    pub async fn of(environment: &mut Environment) -> Result<Option<i64>, OrmError> {
        let Some(user_id) = environment.user_id() else {
            return Ok(None);
        };
        Self::of_user(environment, user_id).await
    }

    pub async fn of_user(
        environment: &mut Environment,
        user_id: i64,
    ) -> Result<Option<i64>, OrmError> {
        environment.enter_sudo();
        let rows = environment
            .browse(Self::USER_MODEL, vec![user_id])
            .read(environment, &["partner_id"])
            .await;
        environment.leave_sudo();
        Ok(rows?
            .first()
            .and_then(|row| row.get("partner_id"))
            .and_then(Value::as_integer))
    }
}
