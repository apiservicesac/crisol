use crisol_core::{FieldKind, Value};
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{Environment, OrmError, RecordSet};
use sqlx::Row;

use crate::models::Device;

/// Logs devices out: the sessions they stand for are deleted, and the
/// devices and their log are marked revoked, in one statement.
pub struct DeviceRevocation;

impl DeviceRevocation {
    /// Characters of the session token hash that name a device.
    pub const IDENTIFIER_LENGTH: i64 = 32;

    pub async fn revoke(
        environment: &mut Environment,
        devices: &RecordSet,
    ) -> Result<(), OrmError> {
        if devices.is_empty() {
            return Ok(());
        }
        let mut parameters = SqlParameters::new();
        let ids = parameters.push_ids(devices.ids());
        let length = parameters.push_value(
            &FieldKind::Integer,
            &Value::Integer(Self::IDENTIFIER_LENGTH),
        )?;
        let sql = format!(
            "WITH chosen AS (SELECT session_identifier FROM res_device WHERE id = ANY({ids})), \
             sessions AS (DELETE FROM auth_session WHERE left(token_hash, {length}::int) IN \
                 (SELECT session_identifier FROM chosen)), \
             devices AS (UPDATE res_device SET revoked = true, write_date = now() \
                 WHERE id = ANY({ids})) \
             UPDATE res_device_log SET revoked = true, write_date = now() \
             WHERE session_identifier IN (SELECT session_identifier FROM chosen)"
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }

    /// Every device of the users but the one of the current session, which
    /// stays logged in (Odoo's `_action_revoke_all_devices`).
    pub async fn revoke_others(
        environment: &mut Environment,
        user_ids: &[i64],
    ) -> Result<(), OrmError> {
        let mut parameters = SqlParameters::new();
        let users = parameters.push_ids(user_ids);
        let current = parameters.push_value(
            &FieldKind::Integer,
            &environment
                .context()
                .session_id()
                .map_or(Value::Null, Value::Integer),
        )?;
        let length = parameters.push_value(
            &FieldKind::Integer,
            &Value::Integer(Self::IDENTIFIER_LENGTH),
        )?;
        let sql = format!(
            "SELECT id FROM res_device WHERE user_id = ANY({users}) AND NOT revoked \
             AND session_identifier IS DISTINCT FROM \
                 (SELECT left(token_hash, {length}::int) FROM auth_session WHERE id = {current})"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let ids = rows
            .iter()
            .map(|row| row.try_get::<i64, _>(0))
            .collect::<Result<Vec<_>, _>>()?;
        Self::revoke(environment, &RecordSet::new(Device::NAME, ids)).await
    }
}
