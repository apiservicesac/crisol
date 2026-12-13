use chrono::{Days, Months, NaiveDate};
use crisol_core::{BoxFuture, FieldKind, FieldValues, Value};
use crisol_module_base::services::ServerActionHandler;
use crisol_orm::{Environment, OrmError};
use serde_json::Value as Json;

use crate::models::Activity;
use crate::services::ActivityStates;

pub struct ActivityScheduleHandler;

impl ActivityScheduleHandler {
    const GENERIC: &'static str = "generic";

    async fn schedule(
        environment: &mut Environment,
        action: &FieldValues,
        model: &str,
        ids: &[i64],
    ) -> Result<Option<Json>, OrmError> {
        if ids.is_empty() {
            return Ok(None);
        }
        let deadline = Self::deadline(environment, action).await?;
        let users = Self::users(environment, action, model, ids).await?;
        let rows = ids
            .iter()
            .zip(users)
            .map(|(id, user)| {
                let mut values = FieldValues::new()
                    .with("res_model", model)
                    .with("res_id", *id)
                    .with("date_deadline", Value::Date(deadline))
                    .with("automated", true);
                for (source, target) in [
                    ("activity_type_id", "activity_type_id"),
                    ("activity_summary", "summary"),
                    ("activity_note", "note"),
                ] {
                    if let Some(value) = action.get(source).filter(|value| !value.is_null()) {
                        values.insert(target, value.clone());
                    }
                }
                if let Some(user) = user {
                    values.insert("user_id", Value::Integer(user));
                }
                values
            })
            .collect();
        environment.create(Activity::NAME, rows).await?;
        Ok(None)
    }

    async fn deadline(
        environment: &mut Environment,
        action: &FieldValues,
    ) -> Result<NaiveDate, OrmError> {
        let today = ActivityStates::today(environment).await?;
        let range = action
            .get("activity_date_deadline_range")
            .and_then(Value::as_integer)
            .and_then(|range| u32::try_from(range).ok())
            .unwrap_or_default();
        let unit = action
            .get("activity_date_deadline_range_type")
            .and_then(Value::as_text)
            .unwrap_or("days");
        let deadline = match unit {
            "weeks" => today.checked_add_days(Days::new(u64::from(range) * 7)),
            "months" => today.checked_add_months(Months::new(range)),
            _ => today.checked_add_days(Days::new(u64::from(range))),
        };
        Ok(deadline.unwrap_or(today))
    }

    async fn users(
        environment: &mut Environment,
        action: &FieldValues,
        model: &str,
        ids: &[i64],
    ) -> Result<Vec<Option<i64>>, OrmError> {
        let specific = action.get("activity_user_id").and_then(Value::as_integer);
        let generic =
            action.get("activity_user_type").and_then(Value::as_text) == Some(Self::GENERIC);
        let field = action
            .get("activity_user_field_name")
            .and_then(Value::as_text)
            .filter(|field| !field.trim().is_empty())
            .map(str::to_owned);
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let Some(field) = field.filter(|field| {
            generic
                && schema
                    .field(field)
                    .is_ok_and(|definition| matches!(definition.kind, FieldKind::Many2one { .. }))
        }) else {
            return Ok(vec![specific; ids.len()]);
        };
        let rows = environment
            .browse(model, ids.to_vec())
            .read(environment, &[&field])
            .await?;
        Ok(ids
            .iter()
            .map(|id| {
                rows.iter()
                    .find(|row| row.get("id").and_then(Value::as_integer) == Some(*id))
                    .and_then(|row| row.get(&field))
                    .and_then(Value::as_integer)
            })
            .collect())
    }
}

impl ServerActionHandler for ActivityScheduleHandler {
    fn state(&self) -> &'static str {
        "next_activity"
    }

    fn run<'a>(
        &'a self,
        environment: &'a mut Environment,
        action: &'a FieldValues,
        model: &'a str,
        ids: &'a [i64],
    ) -> BoxFuture<'a, Result<Option<Json>, OrmError>> {
        Box::pin(Self::schedule(environment, action, model, ids))
    }
}
