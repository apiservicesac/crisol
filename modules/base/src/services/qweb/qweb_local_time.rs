use chrono::{DateTime, NaiveDateTime, Utc};
use crisol_core::ServerDateFormat;
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{Environment, OrmError};
use sqlx::Row;

pub struct QwebLocalTime;

impl QwebLocalTime {
    pub async fn convert(
        environment: &mut Environment,
        moment: DateTime<Utc>,
    ) -> Result<NaiveDateTime, OrmError> {
        let Some(timezone) = environment.context().timezone().map(str::to_owned) else {
            return Ok(moment.naive_utc());
        };
        let mut parameters = SqlParameters::new();
        let moment_placeholder = parameters.push_text(&moment.to_rfc3339());
        let zone_placeholder = parameters.push_text(&timezone);
        let sql = format!(
            "SELECT to_char({moment_placeholder}::timestamptz AT TIME ZONE {zone_placeholder}, 'YYYY-MM-DD HH24:MI:SS') \
             WHERE EXISTS (SELECT 1 FROM pg_timezone_names WHERE name = {zone_placeholder})"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let local = rows
            .first()
            .map(|row| row.try_get::<String, _>(0))
            .transpose()?
            .and_then(|text| NaiveDateTime::parse_from_str(&text, ServerDateFormat::DATETIME).ok());
        Ok(local.unwrap_or_else(|| moment.naive_utc()))
    }
}
