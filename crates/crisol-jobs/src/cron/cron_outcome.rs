use crisol_core::{FieldKind, Value};
use crisol_orm::Environment;
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use sqlx::Row;

use crate::{Cron, JobsError};

pub(crate) struct CronOutcome;

impl CronOutcome {
    pub(crate) const MIN_FAILURE_COUNT_BEFORE_DEACTIVATION: i64 = 5;
    pub(crate) const MIN_DAYS_BEFORE_DEACTIVATION: i64 = 7;

    pub(crate) async fn succeeded(
        environment: &mut Environment,
        cron_id: i64,
    ) -> Result<(), JobsError> {
        let mut parameters = SqlParameters::new();
        let cron = parameters.push_value(&FieldKind::Integer, &Value::Integer(cron_id))?;
        let cron_table = SqlIdentifier::quote(Cron::TABLE)?;
        let sql = format!(
            "UPDATE {cron_table} SET \"lastcall\" = now(), \"failure_count\" = 0, \
                 \"first_failure_date\" = NULL \
             WHERE \"id\" = {cron}"
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }

    pub(crate) async fn failed(
        environment: &mut Environment,
        cron_id: i64,
    ) -> Result<bool, JobsError> {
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
        let cron_table = SqlIdentifier::quote(Cron::TABLE)?;
        let sql = format!(
            "WITH \"previous\" AS ( \
                 SELECT \"id\", \"failure_count\" + 1 >= {count} \
                     AND COALESCE(\"first_failure_date\", now()) + make_interval(days => {days}::int) \
                         < now() AS \"exhausted\" \
                 FROM {cron_table} WHERE \"id\" = {cron}) \
             UPDATE {cron_table} SET \"lastcall\" = now(), \
                 \"active\" = {cron_table}.\"active\" AND NOT \"previous\".\"exhausted\", \
                 \"failure_count\" = CASE WHEN \"previous\".\"exhausted\" THEN 0 \
                     ELSE {cron_table}.\"failure_count\" + 1 END, \
                 \"first_failure_date\" = CASE WHEN \"previous\".\"exhausted\" THEN NULL \
                     ELSE COALESCE({cron_table}.\"first_failure_date\", date_trunc('second', now())) END \
             FROM \"previous\" WHERE {cron_table}.\"id\" = \"previous\".\"id\" \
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
