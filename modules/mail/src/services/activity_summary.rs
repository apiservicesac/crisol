use std::collections::HashMap;

use chrono::NaiveDate;
use crisol_core::{DomainParser, ServerDateFormat, Value};
use crisol_orm::{ComputeArguments, Environment, OrmError, SearchOptions};
use serde_json::{Value as Json, json};

use super::{ActivityStates, NextActivityField};

/// The computed fields of `mail.activity.mixin`: each record's open
/// activity with the nearest deadline, read as the superuser (Odoo's
/// `_compute_activity_state` and siblings).
pub struct ActivitySummary;

impl ActivitySummary {
    pub const MODEL: &'static str = "mail.activity";

    pub async fn compute(
        environment: &mut Environment,
        model: &str,
        arguments: &Json,
        field: NextActivityField,
    ) -> Result<Json, OrmError> {
        let records = ComputeArguments::records(arguments);
        let ids: Vec<i64> = records
            .iter()
            .filter_map(|record| record.get("id").and_then(Json::as_i64))
            .collect();
        if ids.is_empty() {
            return Ok(ComputeArguments::same_for_all(arguments, Json::Bool(false)));
        }
        let domain =
            DomainParser::parse(&json!([["res_model", "=", model], ["res_id", "in", ids]]))?;
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        Self::MODEL,
                        &domain,
                        &[
                            "res_id",
                            "date_deadline",
                            "user_id",
                            "activity_type_id",
                            "summary",
                        ],
                        &SearchOptions::new().order("date_deadline, id"),
                    )
                    .await
            })
            .await;
        let mut next = HashMap::new();
        for row in rows? {
            if let Some(res_id) = row.get("res_id").and_then(Value::as_integer) {
                next.entry(res_id).or_insert(row);
            }
        }
        let today = ActivityStates::today(environment).await?;
        Ok(Json::Array(
            records
                .iter()
                .map(|record| {
                    let activity = record
                        .get("id")
                        .and_then(Json::as_i64)
                        .and_then(|id| next.get(&id));
                    let Some(activity) = activity else {
                        return Json::Bool(false);
                    };
                    match field {
                        NextActivityField::State => match activity.get("date_deadline") {
                            Some(Value::Date(deadline)) => {
                                Json::from(ActivityStates::state_of(*deadline, today))
                            }
                            _ => Json::Bool(false),
                        },
                        NextActivityField::Deadline => match activity.get("date_deadline") {
                            Some(Value::Date(deadline)) => Json::from(Self::iso(*deadline)),
                            _ => Json::Bool(false),
                        },
                        NextActivityField::User => Self::json(activity.get("user_id")),
                        NextActivityField::Type => Self::json(activity.get("activity_type_id")),
                        NextActivityField::Summary => Self::json(activity.get("summary")),
                    }
                })
                .collect(),
        ))
    }

    fn iso(date: NaiveDate) -> String {
        date.format(ServerDateFormat::DATE).to_string()
    }

    fn json(value: Option<&Value>) -> Json {
        match value {
            None | Some(Value::Null) => Json::Bool(false),
            Some(value) => value.to_json(),
        }
    }
}
