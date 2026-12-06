use crisol_core::{FieldKind, Value};
use crisol_orm::Environment;
use crisol_orm::sql::{SqlParameters, SqlStatement};
use sqlx::Row;

use crate::JobsError;

/// Keeps a scheduled action's record of its runs, as Odoo 19's
/// `_update_failure_count`: a success sets `lastcall` and clears the
/// failures; a failure counts, and a cron that failed at least
/// `MIN_FAILURE_COUNT_BEFORE_DEACTIVATION` times in a row over more than
/// `MIN_DAYS_BEFORE_DEACTIVATION` days is deactivated.
pub struct CronOutcome;

impl CronOutcome {
    pub const MIN_FAILURE_COUNT_BEFORE_DEACTIVATION: i64 = 5;
    pub const MIN_DAYS_BEFORE_DEACTIVATION: i64 = 7;

    pub async fn succeeded(environment: &mut Environment, cron_id: i64) -> Result<(), JobsError> {
        let mut parameters = SqlParameters::new();
        let cron = parameters.push_value(&FieldKind::Integer, &Value::Integer(cron_id))?;
        let sql = format!(
            "UPDATE \"ir_cron\" SET \"lastcall\" = now(), \"failure_count\" = 0, \
                 \"first_failure_date\" = NULL \
             WHERE \"id\" = {cron}"
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }

    /// Counts a failed run; returns whether the cron was deactivated.
    pub async fn failed(environment: &mut Environment, cron_id: i64) -> Result<bool, JobsError> {
        let mut parameters = SqlParameters::new();
        let cron = parameters.push_value(&FieldKind::Integer, &Value::Integer(cron_id))?;
        let count = parameters.push_value(
            &FieldKind::Integer,
            &Value::Integer(Self::MIN_FAILURE_COUNT_BEFORE_DEACTIVATION),
        )?;
        let days = parameters.push_value(
            &FieldKind::Integer,
            &Value::Integer(Self::MIN_DAYS_BEFORE_DEACTIVATION),
        )?;
        let sql = format!(
            "WITH \"previous\" AS ( \
                 SELECT \"id\", \"failure_count\" + 1 >= {count} \
                     AND COALESCE(\"first_failure_date\", now()) + make_interval(days => {days}::int) \
                         < now() AS \"exhausted\" \
                 FROM \"ir_cron\" WHERE \"id\" = {cron}) \
             UPDATE \"ir_cron\" SET \"lastcall\" = now(), \
                 \"active\" = \"ir_cron\".\"active\" AND NOT \"previous\".\"exhausted\", \
                 \"failure_count\" = CASE WHEN \"previous\".\"exhausted\" THEN 0 \
                     ELSE \"ir_cron\".\"failure_count\" + 1 END, \
                 \"first_failure_date\" = CASE WHEN \"previous\".\"exhausted\" THEN NULL \
                     ELSE COALESCE(\"ir_cron\".\"first_failure_date\", date_trunc('second', now())) END \
             FROM \"previous\" WHERE \"ir_cron\".\"id\" = \"previous\".\"id\" \
             RETURNING \"previous\".\"exhausted\""
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let deactivated = match rows.first() {
            Some(row) => row.try_get::<bool, _>(0)?,
            None => false,
        };
        if deactivated {
            tracing::warn!(
                cron_id,
                "scheduled action deactivated after failing {} times over {} days; see its failed jobs",
                Self::MIN_FAILURE_COUNT_BEFORE_DEACTIVATION,
                Self::MIN_DAYS_BEFORE_DEACTIVATION
            );
        }
        Ok(deactivated)
    }
}
