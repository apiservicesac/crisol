use chrono::{DateTime, Utc};
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use crate::CronScheduler;

#[model(
    name = "ir.cron",
    description = "Scheduled Actions",
    order = "name, id",
    check(
        name = "check_strictly_positive_interval",
        sql = "interval_number > 0",
        message = "The interval number must be a strictly positive number."
    )
)]
pub struct Cron {
    pub id: i64,
    #[field(string = "Action Name", required, translate)]
    pub name: String,
    #[field(
        string = "Handler",
        help = "The job handler the action runs, registered by a module (base.autovacuum).",
        selection = "handler_get",
        required
    )]
    pub handler: String,
    #[field(string = "Arguments", help = "JSON arguments given to the handler.")]
    pub arguments: Option<serde_json::Value>,
    #[field(string = "Active", default = true)]
    pub active: bool,
    #[field(
        string = "Interval Number",
        help = "Repeat every x.",
        default = 1,
        required
    )]
    pub interval_number: i64,
    #[field(
        string = "Interval Unit",
        selection = [
            ("minutes", "Minutes"),
            ("hours", "Hours"),
            ("days", "Days"),
            ("weeks", "Weeks"),
            ("months", "Months")
        ],
        default = "months",
        required
    )]
    pub interval_type: String,
    #[field(
        string = "Next Execution Date",
        help = "Next planned execution date for this job.",
        default = now(),
        required,
        index
    )]
    pub nextcall: DateTime<Utc>,
    #[field(
        string = "Last Execution Date",
        help = "Previous time the cron ran successfully, provided to the job through the context on the `lastcall` key"
    )]
    pub lastcall: Option<DateTime<Utc>>,
    #[field(
        string = "Priority",
        help = "The priority of the job, as an integer: 0 means higher priority, 10 means lower priority.",
        default = 5
    )]
    pub priority: i64,
    #[field(
        string = "Failure Count",
        help = "The number of consecutive failures of this job. It is automatically reset on success.",
        default = 0
    )]
    pub failure_count: i64,
    #[field(
        string = "First Failure Date",
        help = "The first time the cron failed. It is automatically reset on success."
    )]
    pub first_failure_date: Option<DateTime<Utc>>,
}

#[methods]
impl Cron {
    #[api(write)]
    async fn method_direct_trigger(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = arguments;
        for cron_id in records.ids() {
            CronScheduler::enqueue_now(environment, *cron_id).await?;
        }
        Ok(Json::Bool(true))
    }

    #[api(private)]
    async fn handler_get(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = (records, arguments);
        let options: Vec<Json> = environment
            .registry()
            .job_handlers()
            .map(|(name, _)| json!([name, name]))
            .collect();
        Ok(Json::Array(options))
    }
}
