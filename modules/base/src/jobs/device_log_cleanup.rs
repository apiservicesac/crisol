use crisol_core::{BoxFuture, FieldKind, Value};
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, JobHandler, JobRun, OrmError};

use crate::models::DeviceLog;

/// `base.device_log_gc`: keeps the last device log entry of each session,
/// platform, browser and address (Odoo's `_gc_device_log`); after a first
/// run, only entries superseded since the last one are looked at.
pub struct DeviceLogCleanup;

impl DeviceLogCleanup {
    pub const NAME: &'static str = "base.device_log_gc";

    async fn clean(environment: &mut Environment, job: &JobRun) -> Result<(), OrmError> {
        let mut parameters = SqlParameters::new();
        let since = parameters.push_value(
            &FieldKind::DateTime,
            &job.last_call.map_or(Value::Null, Value::DateTime),
        )?;
        let device_log_table = SqlIdentifier::quote(DeviceLog::TABLE)?;
        let sql = format!(
            "DELETE FROM {device_log_table} AS \"older\" USING {device_log_table} AS \"newer\" \
             WHERE \"older\".\"session_identifier\" = \"newer\".\"session_identifier\" \
               AND \"older\".\"platform\" IS NOT DISTINCT FROM \"newer\".\"platform\" \
               AND \"older\".\"browser\" IS NOT DISTINCT FROM \"newer\".\"browser\" \
               AND \"older\".\"ip_address\" IS NOT DISTINCT FROM \"newer\".\"ip_address\" \
               AND \"older\".\"last_activity\" < \"newer\".\"last_activity\" \
               AND ({since}::timestamptz IS NULL OR \"newer\".\"last_activity\" >= {since}::timestamptz)"
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }
}

impl JobHandler for DeviceLogCleanup {
    fn name(&self) -> &str {
        Self::NAME
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        job: &'a JobRun,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::clean(environment, job))
    }

    fn autovacuum(&self) -> bool {
        true
    }
}
