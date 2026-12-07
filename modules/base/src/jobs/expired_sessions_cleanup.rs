use crisol_core::{BoxFuture, FieldKind, Value};
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, JobHandler, JobRun, OrmError};

use crate::models::{Device, DeviceLog, Session};
use crate::services::DeviceRevocation;

/// `base.session_gc`: deletes expired sessions and marks revoked the
/// devices and device log entries whose session no longer exists (Odoo's
/// session store vacuum and `res.device.log` `__update_revoked`).
pub struct ExpiredSessionsCleanup;

impl ExpiredSessionsCleanup {
    pub const NAME: &'static str = "base.session_gc";

    async fn clean(environment: &mut Environment) -> Result<(), OrmError> {
        let mut parameters = SqlParameters::new();
        let length = parameters.push_value(
            &FieldKind::Integer,
            &Value::Integer(DeviceRevocation::IDENTIFIER_LENGTH),
        )?;
        let device_log_table = SqlIdentifier::quote(DeviceLog::TABLE)?;
        let session_table = SqlIdentifier::quote(Session::TABLE)?;
        let device_table = SqlIdentifier::quote(Device::TABLE)?;
        let sql = format!(
            "WITH \"expired\" AS (DELETE FROM {session_table} WHERE \"expires_at\" <= now()), \
             \"live\" AS (SELECT left(\"token_hash\", {length}::int) AS \"identifier\" \
                 FROM {session_table} WHERE \"expires_at\" > now()), \
             \"devices\" AS (UPDATE {device_table} SET \"revoked\" = true, \"write_date\" = now() \
                 WHERE NOT \"revoked\" AND NOT EXISTS (SELECT 1 FROM \"live\" \
                     WHERE \"live\".\"identifier\" = {device_table}.\"session_identifier\")) \
             UPDATE {device_log_table} SET \"revoked\" = true, \"write_date\" = now() \
             WHERE NOT \"revoked\" AND NOT EXISTS (SELECT 1 FROM \"live\" \
                 WHERE \"live\".\"identifier\" = {device_log_table}.\"session_identifier\")"
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }
}

impl JobHandler for ExpiredSessionsCleanup {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        job: &'a JobRun,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        let _ = job;
        Box::pin(Self::clean(environment))
    }

    fn autovacuum(&self) -> bool {
        true
    }
}
