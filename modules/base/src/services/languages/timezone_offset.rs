use std::collections::HashMap;

use crisol_core::{FieldKind, Value};
use crisol_orm::sql::{ColumnValues, SqlParameters, SqlStatement};
use crisol_orm::{ComputeArguments, Environment, OrmError};
use serde_json::Value as Json;
use sqlx::Row;

/// The current UTC offset of each record's timezone as `+HHMM` (Odoo's
/// `tz_offset`, `strftime('%z')`), taken from PostgreSQL's timezone
/// database; no timezone, or an unknown one, is UTC.
pub struct TimezoneOffset;

impl TimezoneOffset {
    pub const UTC: &'static str = "+0000";

    pub async fn of(environment: &mut Environment, arguments: &Json) -> Result<Json, OrmError> {
        let records = ComputeArguments::records(arguments);
        let mut names: Vec<String> = records
            .iter()
            .filter_map(|record| record["tz"].as_str().map(str::to_owned))
            .collect();
        names.sort();
        names.dedup();
        let mut values = ColumnValues::for_kind(&FieldKind::Char)?;
        for name in &names {
            values.push(&Value::Text(name.clone()))?;
        }
        let mut parameters = SqlParameters::new();
        let placeholder = parameters.push_array(values);
        let sql = format!(
            "SELECT name, (extract(epoch FROM utc_offset) / 60)::bigint \
             FROM pg_timezone_names WHERE name = ANY({placeholder})"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let mut offsets = HashMap::new();
        for row in rows {
            let name: String = row.try_get(0)?;
            let minutes: i64 = row.try_get(1)?;
            offsets.insert(name, Self::format(minutes));
        }
        Ok(Json::Array(
            records
                .iter()
                .map(|record| {
                    let offset = record["tz"]
                        .as_str()
                        .and_then(|name| offsets.get(name))
                        .map_or(Self::UTC, String::as_str);
                    Json::from(offset)
                })
                .collect(),
        ))
    }

    /// `+HHMM` for an offset in minutes.
    fn format(minutes: i64) -> String {
        let sign = if minutes < 0 { '-' } else { '+' };
        let minutes = minutes.abs();
        format!("{sign}{:02}{:02}", minutes / 60, minutes % 60)
    }
}
