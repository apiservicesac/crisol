use chrono::Utc;
use crisol_core::{FieldKind, FieldValues, Value};
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{Environment, OrmError};

use crate::{ClientDescription, SessionToken};

/// Keeps `res.device` (one row per session) and `res.device.log` (its
/// history) up to date: a device at login, then at most one update an hour
/// per session, or when its address changes. Revoking a device deletes its
/// sessions.
pub struct DeviceTracker;

impl DeviceTracker {
    pub const DEVICE_MODEL: &'static str = "res.device";
    pub const DEVICE_LOG_MODEL: &'static str = "res.device.log";
    /// Characters of the session hash naming a device: enough to tell
    /// sessions apart, not enough to log in.
    pub const IDENTIFIER_LENGTH: usize = 32;
    /// Activity closer than this to the last one is not written.
    pub const REFRESH_INTERVAL: &'static str = "1 hour";

    pub fn identifier(token: &SessionToken) -> String {
        token.digest()[..Self::IDENTIFIER_LENGTH].to_owned()
    }

    /// A new session: its device and the first entry of its log.
    pub async fn register(
        environment: &mut Environment,
        user_id: i64,
        token: &SessionToken,
        client: &ClientDescription,
    ) -> Result<(), OrmError> {
        let now = Value::DateTime(Utc::now());
        let values = FieldValues::new()
            .with("session_identifier", Self::identifier(token))
            .with("user_id", user_id)
            .with("platform", Self::optional(client.platform()))
            .with("browser", Self::optional(client.browser()))
            .with("ip_address", Self::optional(client.ip_address.as_deref()))
            .with("device_type", client.device_type())
            .with("first_activity", now.clone())
            .with("last_activity", now);
        environment.enter_sudo();
        let created = environment
            .create(Self::DEVICE_MODEL, vec![values.clone()])
            .await;
        let logged = match created {
            Ok(_) => environment
                .create(Self::DEVICE_LOG_MODEL, vec![values])
                .await
                .map(|_| ()),
            Err(error) => Err(error),
        };
        environment.leave_sudo();
        logged
    }

    /// A request of a session: refreshes its device when the last activity is
    /// older than the interval or the address changed, and logs it.
    pub async fn touch(
        environment: &mut Environment,
        token: &SessionToken,
        client: &ClientDescription,
    ) -> Result<(), OrmError> {
        let mut parameters = SqlParameters::new();
        let identifier = parameters.push_text(&Self::identifier(token));
        let address = parameters.push_value(
            &FieldKind::Char,
            &Self::optional(client.ip_address.as_deref()),
        )?;
        let interval = parameters.push_text(Self::REFRESH_INTERVAL);
        let sql = format!(
            "WITH refreshed AS ( \
                 UPDATE res_device SET last_activity = now(), write_date = now(), \
                        ip_address = COALESCE({address}, ip_address) \
                 WHERE session_identifier = {identifier} AND NOT revoked \
                   AND (last_activity < now() - {interval}::interval \
                        OR ip_address IS DISTINCT FROM COALESCE({address}, ip_address)) \
                 RETURNING session_identifier, platform, browser, ip_address, device_type, \
                           user_id, first_activity, last_activity) \
             INSERT INTO res_device_log (session_identifier, platform, browser, ip_address, \
                    device_type, user_id, first_activity, last_activity, revoked, \
                    create_date, write_date) \
             SELECT session_identifier, platform, browser, ip_address, device_type, user_id, \
                    first_activity, last_activity, false, now(), now() FROM refreshed"
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }

    fn optional(text: Option<&str>) -> Value {
        text.filter(|text| !text.is_empty())
            .map_or(Value::Null, Value::from)
    }
}
