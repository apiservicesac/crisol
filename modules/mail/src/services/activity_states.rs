use chrono::NaiveDate;
use crisol_core::ServerDateFormat;
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{ComputeArguments, Environment, OrmError};
use serde_json::Value as Json;
use sqlx::Row;

/// Where an activity stands against today in the user's timezone (Odoo's
/// `_compute_state_from_date`): overdue, today, planned, or done once
/// archived.
pub struct ActivityStates;

impl ActivityStates {
    pub const OVERDUE: &'static str = "overdue";
    pub const TODAY: &'static str = "today";
    pub const PLANNED: &'static str = "planned";
    pub const DONE: &'static str = "done";

    pub fn state_of(deadline: NaiveDate, today: NaiveDate) -> &'static str {
        match deadline.signed_duration_since(today).num_days() {
            days if days < 0 => Self::OVERDUE,
            0 => Self::TODAY,
            _ => Self::PLANNED,
        }
    }

    /// Today's date in the environment's timezone (UTC without one).
    pub async fn today(environment: &mut Environment) -> Result<NaiveDate, OrmError> {
        let mut parameters = SqlParameters::new();
        let timezone = parameters.push_text(environment.context().timezone().unwrap_or("UTC"));
        let rows = environment
            .fetch_all(SqlStatement::new(
                format!("SELECT (now() AT TIME ZONE {timezone})::date"),
                parameters,
            ))
            .await?;
        let row = rows.first().ok_or(sqlx::Error::RowNotFound)?;
        Ok(row.try_get::<NaiveDate, _>(0)?)
    }

    /// Compute method of `mail.activity.state`.
    pub async fn compute(
        environment: &mut Environment,
        arguments: &Json,
    ) -> Result<Json, OrmError> {
        let today = Self::today(environment).await?;
        Ok(Json::Array(
            ComputeArguments::records(arguments)
                .iter()
                .map(|record| {
                    if record.get("active") == Some(&Json::Bool(false)) {
                        return Json::from(Self::DONE);
                    }
                    record
                        .get("date_deadline")
                        .and_then(Json::as_str)
                        .and_then(|text| {
                            NaiveDate::parse_from_str(text, ServerDateFormat::DATE).ok()
                        })
                        .map_or(Json::Bool(false), |deadline| {
                            Json::from(Self::state_of(deadline, today))
                        })
                })
                .collect(),
        ))
    }
}
