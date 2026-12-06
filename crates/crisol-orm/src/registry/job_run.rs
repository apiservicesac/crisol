use chrono::{DateTime, Utc};

/// What a job handler is given about the job it runs.
#[derive(Debug, Clone, PartialEq)]
pub struct JobRun {
    /// The `crisol.job` record.
    pub job_id: i64,
    /// The job's JSON arguments (`{}` when it has none).
    pub arguments: serde_json::Value,
    /// 1 for the first run, then one more at each retry.
    pub attempt: i64,
    /// The scheduled action (`ir.cron`) that queued the job, if any.
    pub cron_id: Option<i64>,
    /// When that scheduled action last ran (Odoo's `lastcall` context key).
    pub last_call: Option<DateTime<Utc>>,
}
