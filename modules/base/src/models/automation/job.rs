use chrono::{DateTime, Utc};
use crisol_core::typed::Many2one;
use crisol_jobs::JobQueue;
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};

use crate::models::{Cron, User};

/// `crisol.job`: work queued for the background workers. A job is inserted
/// in the transaction that queues it, so it exists only if that transaction
/// commits; workers claim pending jobs with `FOR UPDATE SKIP LOCKED`, run
/// their handler and retry failures later (`crisol-jobs`, `docs/10-jobs.md`).
#[model(name = "crisol.job", description = "Job", order = "id desc", unaudited)]
pub struct Job {
    pub id: i64,
    #[field(string = "Name", required)]
    pub name: String,
    #[field(
        string = "Handler",
        help = "The job handler that runs the job, registered by a module (base.autovacuum).",
        required,
        index
    )]
    pub handler: String,
    #[field(string = "Arguments", help = "JSON arguments given to the handler.")]
    pub arguments: Option<serde_json::Value>,
    #[field(
        string = "Status",
        selection = [
            ("pending", "Pending"),
            ("running", "Running"),
            ("done", "Done"),
            ("failed", "Failed"),
            ("cancelled", "Cancelled")
        ],
        default = "pending",
        required,
        index
    )]
    pub state: String,
    #[field(
        string = "Priority",
        help = "The priority of the job, as an integer: 0 means higher priority, 10 means lower priority.",
        default = 10
    )]
    pub priority: i64,
    #[field(
        string = "Scheduled Date",
        help = "The job runs from this moment on.",
        default = now(),
        required,
        index
    )]
    pub date_scheduled: DateTime<Utc>,
    #[field(string = "Start Date", help = "When the last run started.")]
    pub date_started: Option<DateTime<Utc>>,
    #[field(string = "Date Done", help = "When the job finished.")]
    pub date_done: Option<DateTime<Utc>>,
    #[field(string = "Attempts", help = "Runs started so far.", default = 0)]
    pub attempts: i64,
    #[field(
        string = "Max. Attempts",
        help = "Runs before the job fails for good; a failed run is retried later, waiting longer each time.",
        default = 5
    )]
    pub max_attempts: i64,
    #[field(
        string = "Lease Expiration",
        help = "A running job whose worker stopped is queued again after this moment."
    )]
    pub lease_expiration_date: Option<DateTime<Utc>>,
    #[field(string = "Worker", help = "The process that runs or ran the job.")]
    pub worker: Option<String>,
    #[field(string = "Error", help = "Why the last run failed.", text)]
    pub error: Option<String>,
    #[field(
        string = "Scheduled Action",
        help = "The scheduled action that queued the job.",
        index,
        on_delete = "set_null"
    )]
    pub cron_id: Many2one<Cron>,
    #[field(
        string = "User",
        help = "The job runs as this user, with their access rights; without one, as the superuser.",
        on_delete = "set_null"
    )]
    pub user_id: Many2one<User>,
}

#[methods]
impl Job {
    /// Takes the pending jobs out of the queue.
    #[api(write)]
    async fn action_cancel(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let _ = arguments;
        JobQueue::cancel(environment, records.ids()).await?;
        Ok(serde_json::Value::Bool(true))
    }

    /// Queues failed and cancelled jobs again, with all their attempts.
    #[api(write)]
    async fn action_requeue(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let _ = arguments;
        JobQueue::requeue(environment, records.ids()).await?;
        Ok(serde_json::Value::Bool(true))
    }
}
