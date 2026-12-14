use chrono::{Days, Months, NaiveDate};
use crisol_core::{CodeTerm, Domain, FieldValues, Order, Value};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;

use super::{EmailLayout, MessagePoster, PostedMessage};
use crate::MailModule;
use crate::models::{Activity, ActivityPlan, ActivityPlanTemplate};

pub struct ActivityPlanStep {
    pub activity_type_id: i64,
    pub activity_type: String,
    pub summary: Option<String>,
    pub note: Option<String>,
    pub user_id: Option<i64>,
    pub deadline: NaiveDate,
}

pub struct ActivityPlans;

impl ActivityPlans {
    pub const NO_RESPONSIBLE: CodeTerm = CodeTerm::new(
        MailModule::NAME,
        "Choose who does the activities the plan asks for at launch.",
        file!(),
    );
    pub const STARTED: CodeTerm =
        CodeTerm::new(MailModule::NAME, "The plan «%s» has been started", file!());
    pub const MESSAGES: [CodeTerm; 2] = [Self::NO_RESPONSIBLE, Self::STARTED];
    const FIELDS: [&'static str; 8] = [
        "activity_type_id",
        "summary",
        "note",
        "responsible_type",
        "responsible_id",
        "delay_count",
        "delay_unit",
        "delay_from",
    ];

    pub fn deadline(plan_date: NaiveDate, count: i64, unit: &str, from: &str) -> NaiveDate {
        let count = count.unsigned_abs();
        let before = from == "before_plan_date";
        match unit {
            "weeks" => Self::shift_days(plan_date, count * 7, before),
            "months" => {
                let months = Months::new(u32::try_from(count).unwrap_or(u32::MAX));
                if before {
                    plan_date.checked_sub_months(months)
                } else {
                    plan_date.checked_add_months(months)
                }
                .unwrap_or(plan_date)
            }
            _ => Self::shift_days(plan_date, count, before),
        }
    }

    fn shift_days(date: NaiveDate, days: u64, before: bool) -> NaiveDate {
        if before {
            date.checked_sub_days(Days::new(days))
        } else {
            date.checked_add_days(Days::new(days))
        }
        .unwrap_or(date)
    }

    pub async fn steps(
        environment: &mut Environment,
        plan_id: i64,
        plan_date: NaiveDate,
        on_demand_user: Option<i64>,
    ) -> Result<Vec<ActivityPlanStep>, OrmError> {
        let rows = environment
            .search_read(
                ActivityPlanTemplate::NAME,
                &Domain::equal("plan_id", json!(plan_id)),
                &Self::FIELDS,
                &SearchOptions::new().order(Order::by("sequence").then_by("id")),
            )
            .await?;
        let type_ids: Vec<i64> = rows
            .iter()
            .filter_map(|row| row.get("activity_type_id").and_then(Value::as_integer))
            .collect();
        let type_names = environment
            .display_names(crate::models::ActivityType::NAME, &type_ids)
            .await?;
        Ok(rows
            .iter()
            .map(|row| {
                let text = |name: &str| row.get(name).and_then(Value::as_text).map(str::to_owned);
                let activity_type_id = row
                    .get("activity_type_id")
                    .and_then(Value::as_integer)
                    .unwrap_or_default();
                let user_id = if text("responsible_type").as_deref() == Some("other") {
                    row.get("responsible_id").and_then(Value::as_integer)
                } else {
                    on_demand_user
                };
                ActivityPlanStep {
                    activity_type_id,
                    activity_type: type_names
                        .get(&activity_type_id)
                        .cloned()
                        .unwrap_or_default(),
                    summary: text("summary"),
                    note: text("note"),
                    user_id,
                    deadline: Self::deadline(
                        plan_date,
                        row.get("delay_count")
                            .and_then(Value::as_integer)
                            .unwrap_or_default(),
                        &text("delay_unit").unwrap_or_default(),
                        &text("delay_from").unwrap_or_default(),
                    ),
                }
            })
            .collect())
    }

    pub async fn needs_responsible(
        environment: &mut Environment,
        plan_id: i64,
    ) -> Result<bool, OrmError> {
        let count = environment
            .search_count(
                ActivityPlanTemplate::NAME,
                &Domain::equal("plan_id", json!(plan_id))
                    .and(Domain::equal("responsible_type", json!("on_demand"))),
                &SearchOptions::new(),
            )
            .await?;
        Ok(count > 0)
    }

    pub async fn launch(
        environment: &mut Environment,
        plan_id: i64,
        model: &str,
        res_ids: &[i64],
        plan_date: NaiveDate,
        on_demand_user: Option<i64>,
    ) -> Result<Vec<i64>, OrmError> {
        let steps = Self::steps(environment, plan_id, plan_date, on_demand_user).await?;
        if steps.iter().any(|step| step.user_id.is_none()) {
            return Err(environment.user_error(Self::NO_RESPONSIBLE));
        }
        let mut rows = Vec::with_capacity(steps.len() * res_ids.len());
        for res_id in res_ids {
            for step in &steps {
                let mut values = FieldValues::new()
                    .with("res_model", model)
                    .with("res_id", *res_id)
                    .with("activity_type_id", step.activity_type_id)
                    .with("date_deadline", Value::Date(step.deadline))
                    .with("user_id", step.user_id.unwrap_or_default());
                if let Some(summary) = &step.summary {
                    values.insert("summary", Value::Text(summary.clone()));
                }
                if let Some(note) = &step.note {
                    values.insert("note", Value::Text(note.clone()));
                }
                rows.push(values);
            }
        }
        let created = environment
            .create(Activity::NAME, rows)
            .await?
            .ids()
            .to_vec();
        let names = environment
            .display_names(ActivityPlan::NAME, &[plan_id])
            .await?;
        let title = environment.translate(&Self::STARTED).replace(
            "%s",
            &EmailLayout::escape(names.get(&plan_id).map_or("", String::as_str)),
        );
        let items: String = steps
            .iter()
            .map(|step| {
                format!(
                    "<li>{}: {}</li>",
                    step.deadline.format("%Y-%m-%d"),
                    EmailLayout::escape(step.summary.as_deref().unwrap_or(&step.activity_type))
                )
            })
            .collect();
        let body = format!("<p>{title}</p><ul>{items}</ul>");
        for res_id in res_ids {
            MessagePoster::post(environment, model, *res_id, &PostedMessage::note(&body)).await?;
        }
        Ok(created)
    }
}
