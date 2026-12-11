use chrono::{DateTime, Utc};

#[derive(Debug, Clone, PartialEq)]
pub struct JobRun {
    pub job_id: i64,
    pub arguments: serde_json::Value,
    pub attempt: i64,
    pub cron_id: Option<i64>,
    pub last_call: Option<DateTime<Utc>>,
}
