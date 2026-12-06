use chrono::{DateTime, Utc};
use crisol_orm::JobRun;

/// A job a worker claimed: it is `running` under this attempt number,
/// which fences every later update of the row.
#[derive(Debug, Clone, PartialEq)]
pub struct ClaimedJob {
    pub id: i64,
    pub name: String,
    pub handler: String,
    pub arguments: serde_json::Value,
    pub attempt: i64,
    pub max_attempts: i64,
    pub cron_id: Option<i64>,
    pub user_id: Option<i64>,
    /// The `lastcall` of the job's scheduled action.
    pub last_call: Option<DateTime<Utc>>,
}

impl ClaimedJob {
    /// What the handler is told about the job.
    pub fn run(&self) -> JobRun {
        JobRun {
            job_id: self.id,
            arguments: self.arguments.clone(),
            attempt: self.attempt,
            cron_id: self.cron_id,
            last_call: self.last_call,
        }
    }
}
