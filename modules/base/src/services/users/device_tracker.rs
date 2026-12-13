use chrono::Utc;
use crisol_core::{BoxFuture, FieldKind, FieldValues, Value};
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, OrmError};
use crisol_security::{ClientDescription, SessionObserver, SessionOpening, SessionToken};

use crate::models::{Device, DeviceLog};

pub struct DeviceTracker;

impl DeviceTracker {
    pub const IDENTIFIER_LENGTH: usize = 32;
    const REFRESH_INTERVAL: &'static str = "1 hour";

    pub fn identifier(token: &SessionToken) -> String {
        token.digest()[..Self::IDENTIFIER_LENGTH].to_owned()
    }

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
        environment
            .as_superuser(async |environment| {
                environment
                    .create(Device::NAME, vec![values.clone()])
                    .await?;
                environment.create(DeviceLog::NAME, vec![values]).await?;
                Ok(())
            })
            .await
    }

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
        let devices = SqlIdentifier::quote(Device::TABLE)?;
        let device_log = SqlIdentifier::quote(DeviceLog::TABLE)?;
        let sql = format!(
            "WITH refreshed AS ( \
                 UPDATE {devices} SET last_activity = now(), write_date = now(), \
                        ip_address = COALESCE({address}, ip_address) \
                 WHERE session_identifier = {identifier} AND NOT revoked \
                   AND (last_activity < now() - {interval}::interval \
                        OR ip_address IS DISTINCT FROM COALESCE({address}, ip_address)) \
                 RETURNING session_identifier, platform, browser, ip_address, device_type, \
                           user_id, first_activity, last_activity) \
             INSERT INTO {device_log} (session_identifier, platform, browser, ip_address, \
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

impl SessionObserver for DeviceTracker {
    fn opened<'a>(
        &'a self,
        environment: &'a mut Environment,
        opening: &'a SessionOpening<'a>,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::register(
            environment,
            opening.user_id,
            opening.token,
            opening.client,
        ))
    }

    fn used<'a>(
        &'a self,
        environment: &'a mut Environment,
        token: &'a SessionToken,
        client: &'a ClientDescription,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::touch(environment, token, client))
    }
}
