use crisol_core::{FieldKind, Value};
use crisol_orm::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crisol_orm::{Environment, ModelSchema};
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
        let [
            lastcall_column,
            failure_count_column,
            first_failure_date_column,
            id_column,
        ] = SqlIdentifier::quote_all([
            Cron::FIELD_LASTCALL,
            Cron::FIELD_FAILURE_COUNT,
            Cron::FIELD_FIRST_FAILURE_DATE,
            ModelSchema::ID,
        ])?;
        let sql = format!(
            "UPDATE {cron_table} SET {lastcall_column} = now(), {failure_count_column} = 0, \
                 {first_failure_date_column} = NULL \
             WHERE {id_column} = {cron}"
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
        let [
            id_column,
            failure_count_column,
            first_failure_date_column,
            lastcall_column,
            active_column,
        ] = SqlIdentifier::quote_all([
            ModelSchema::ID,
            Cron::FIELD_FAILURE_COUNT,
            Cron::FIELD_FIRST_FAILURE_DATE,
            Cron::FIELD_LASTCALL,
            Cron::FIELD_ACTIVE,
        ])?;
        let sql = format!(
            "WITH previous AS ( \
                 SELECT {id_column}, {failure_count_column} + 1 >= {count} \
                     AND COALESCE({first_failure_date_column}, now()) + make_interval(days => {days}::int) \
                         < now() AS exhausted \
                 FROM {cron_table} WHERE {id_column} = {cron}) \
             UPDATE {cron_table} SET {lastcall_column} = now(), \
                 {active_column} = {cron_table}.{active_column} AND NOT previous.exhausted, \
                 {failure_count_column} = CASE WHEN previous.exhausted THEN 0 \
                     ELSE {cron_table}.{failure_count_column} + 1 END, \
                 {first_failure_date_column} = CASE WHEN previous.exhausted THEN NULL \
                     ELSE COALESCE({cron_table}.{first_failure_date_column}, date_trunc('second', now())) END \
             FROM previous WHERE {cron_table}.{id_column} = previous.{id_column} \
             RETURNING previous.exhausted"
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
