use chrono::{NaiveDate, Utc};
use crisol_core::typed::{Html, Many2one};
use crisol_core::{CodeTerm, FieldValues, Value};
use crisol_macros::{methods, model};
use crisol_module_base::models::User;
use crisol_module_base::services::ActionResponse;
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use super::{Activity, ActivityPlan, ActivityType};
use crate::MailModule;
use crate::services::{ActivityPlans, EmailLayout};

#[model(
    name = "mail.activity.schedule",
    description = "Activity schedule plan Wizard",
    transient
)]
pub struct ActivitySchedule {
    pub id: i64,
    #[field(string = "Model", required)]
    pub res_model: String,
    #[field(
        string = "Document IDs",
        help = "JSON list of the records",
        text,
        required
    )]
    pub res_ids: String,
    #[field(string = "Plan", on_delete = "cascade")]
    pub plan_id: Option<Many2one<ActivityPlan>>,
    #[field(string = "Plan Date", default = today())]
    pub plan_date: Option<NaiveDate>,
    #[field(string = "Assigned To", default = user(), on_delete = "cascade")]
    pub plan_on_demand_user_id: Option<Many2one<User>>,
    #[field(
        string = "Has on demand responsible",
        compute = "compute_has_on_demand_responsible",
        depends = ["plan_id"]
    )]
    pub has_on_demand_responsible: bool,
    #[field(
        string = "Summary",
        compute = "compute_plan_summary",
        depends = ["plan_id", "plan_date", "plan_on_demand_user_id"]
    )]
    pub plan_summary: Option<Html>,
    #[field(string = "Activity Type", on_delete = "cascade")]
    pub activity_type_id: Option<Many2one<ActivityType>>,
    #[field(string = "Summary")]
    pub summary: Option<String>,
    #[field(string = "Note")]
    pub note: Option<Html>,
    #[field(string = "Due Date", default = today())]
    pub date_deadline: Option<NaiveDate>,
    #[field(string = "Assigned to", default = user(), on_delete = "cascade")]
    pub activity_user_id: Option<Many2one<User>>,
}

#[methods]
impl ActivitySchedule {
    pub const NO_TYPE: CodeTerm = CodeTerm::new(
        MailModule::NAME,
        "Choose the type of the activity to schedule.",
        file!(),
    );

    #[api(private)]
    async fn compute_has_on_demand_responsible(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let mut flags = Vec::new();
        for record in ComputeArguments::records(&arguments) {
            flags.push(Json::Bool(
                match record.get("plan_id").and_then(Json::as_i64) {
                    Some(plan_id) => ActivityPlans::needs_responsible(environment, plan_id).await?,
                    None => false,
                },
            ));
        }
        Ok(Json::Array(flags))
    }

    #[api(private)]
    async fn compute_plan_summary(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let mut summaries = Vec::new();
        for record in ComputeArguments::records(&arguments) {
            let Some(plan_id) = record.get("plan_id").and_then(Json::as_i64) else {
                summaries.push(Json::Bool(false));
                continue;
            };
            let plan_date = Self::date(record.get("plan_date"));
            let user = record.get("plan_on_demand_user_id").and_then(Json::as_i64);
            let steps = ActivityPlans::steps(environment, plan_id, plan_date, user).await?;
            let user_ids: Vec<i64> = steps.iter().filter_map(|step| step.user_id).collect();
            let users = environment.display_names(User::NAME, &user_ids).await?;
            let items: String = steps
                .iter()
                .map(|step| {
                    let who = step
                        .user_id
                        .and_then(|id| users.get(&id))
                        .map_or(String::new(), |name| {
                            format!(" ({})", EmailLayout::escape(name))
                        });
                    format!(
                        "<li>{} · {}{who}</li>",
                        step.deadline.format("%Y-%m-%d"),
                        EmailLayout::escape(step.summary.as_deref().unwrap_or(&step.activity_type))
                    )
                })
                .collect();
            summaries.push(Json::String(format!("<ul>{items}</ul>")));
        }
        Ok(Json::Array(summaries))
    }

    #[api(write, description = "Launch the chosen plan on the records")]
    async fn action_schedule_plan(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        for wizard in Self::wizards(environment, &records).await? {
            let (model, res_ids) = Self::documents(&wizard);
            let Some(plan_id) = wizard.get("plan_id").and_then(Value::as_integer) else {
                continue;
            };
            let plan_date = match wizard.get("plan_date") {
                Some(Value::Date(date)) => *date,
                _ => Utc::now().date_naive(),
            };
            let user = wizard
                .get("plan_on_demand_user_id")
                .and_then(Value::as_integer);
            ActivityPlans::launch(environment, plan_id, &model, &res_ids, plan_date, user).await?;
        }
        records.unlink(environment).await?;
        Ok(ActionResponse::CloseWindow.into())
    }

    #[api(write, description = "Schedule the activity on the records")]
    async fn action_schedule_activities(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        for wizard in Self::wizards(environment, &records).await? {
            let (model, res_ids) = Self::documents(&wizard);
            let Some(activity_type_id) = wizard.get("activity_type_id").and_then(Value::as_integer)
            else {
                return Err(environment.user_error(Self::NO_TYPE));
            };
            let deadline = match wizard.get("date_deadline") {
                Some(Value::Date(date)) => *date,
                _ => Utc::now().date_naive(),
            };
            let user_id = wizard
                .get("activity_user_id")
                .and_then(Value::as_integer)
                .or_else(|| environment.context().user_id())
                .unwrap_or_default();
            let rows = res_ids
                .iter()
                .map(|res_id| {
                    let mut values = FieldValues::new()
                        .with("res_model", model.as_str())
                        .with("res_id", *res_id)
                        .with("activity_type_id", activity_type_id)
                        .with("date_deadline", Value::Date(deadline))
                        .with("user_id", user_id);
                    for field in ["summary", "note"] {
                        if let Some(Value::Text(text)) = wizard.get(field) {
                            values.insert(field, Value::Text(text.clone()));
                        }
                    }
                    values
                })
                .collect();
            environment.create(Activity::NAME, rows).await?;
        }
        records.unlink(environment).await?;
        Ok(ActionResponse::CloseWindow.into())
    }

    async fn wizards(
        environment: &mut Environment,
        records: &RecordSet,
    ) -> Result<Vec<FieldValues>, OrmError> {
        records
            .read(
                environment,
                &[
                    "res_model",
                    "res_ids",
                    "plan_id",
                    "plan_date",
                    "plan_on_demand_user_id",
                    "activity_type_id",
                    "summary",
                    "note",
                    "date_deadline",
                    "activity_user_id",
                ],
            )
            .await
    }

    fn documents(wizard: &FieldValues) -> (String, Vec<i64>) {
        let model = wizard
            .get("res_model")
            .and_then(Value::as_text)
            .unwrap_or_default()
            .to_owned();
        let res_ids = wizard
            .get("res_ids")
            .and_then(Value::as_text)
            .and_then(|text| serde_json::from_str(text).ok())
            .unwrap_or_default();
        (model, res_ids)
    }

    fn date(value: Option<&Json>) -> NaiveDate {
        value
            .and_then(Json::as_str)
            .and_then(|text| {
                NaiveDate::parse_from_str(&text[..text.len().min(10)], "%Y-%m-%d").ok()
            })
            .unwrap_or_else(|| Utc::now().date_naive())
    }
}
