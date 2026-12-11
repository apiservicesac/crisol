use chrono::{DateTime, Utc};
use crisol_core::{FieldValues, Value};

/// A job to queue with `JobQueue::enqueue`: the handler to run and how.
#[derive(Debug, Clone, PartialEq)]
pub struct NewJob {
    pub handler: String,
    pub name: Option<String>,
    pub arguments: serde_json::Value,
    pub priority: i64,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub max_attempts: i64,
    pub cron_id: Option<i64>,
    pub user_id: Option<i64>,
}

impl NewJob {
    /// Odoo's lowest cron priority; scheduled actions use their own.
    pub(crate) const DEFAULT_PRIORITY: i64 = 10;
    pub(crate) const DEFAULT_MAX_ATTEMPTS: i64 = 5;

    /// A job of `handler` (`base.autovacuum`) without arguments, to run as
    /// soon as possible, retried up to `DEFAULT_MAX_ATTEMPTS` runs.
    pub fn new(handler: &str) -> Self {
        Self {
            handler: handler.to_owned(),
            name: None,
            arguments: serde_json::Value::Object(serde_json::Map::new()),
            priority: Self::DEFAULT_PRIORITY,
            scheduled_at: None,
            max_attempts: Self::DEFAULT_MAX_ATTEMPTS,
            cron_id: None,
            user_id: None,
        }
    }

    /// The name shown in the jobs list; the handler's name otherwise.
    pub fn named(mut self, name: &str) -> Self {
        self.name = Some(name.to_owned());
        self
    }

    pub fn arguments(mut self, arguments: serde_json::Value) -> Self {
        self.arguments = arguments;
        self
    }

    /// 0 runs first, 10 last.
    pub fn priority(mut self, priority: i64) -> Self {
        self.priority = priority;
        self
    }

    /// Not before this moment.
    pub fn scheduled_at(mut self, moment: DateTime<Utc>) -> Self {
        self.scheduled_at = Some(moment);
        self
    }

    /// Runs before the job fails for good (1: never retried).
    pub fn max_attempts(mut self, attempts: i64) -> Self {
        self.max_attempts = attempts.max(1);
        self
    }

    /// The scheduled action the job runs for.
    pub(crate) fn for_cron(mut self, cron_id: i64) -> Self {
        self.cron_id = Some(cron_id);
        self
    }

    /// Runs as this user with their access rights (the superuser otherwise).
    pub fn run_as(mut self, user_id: i64) -> Self {
        self.user_id = Some(user_id);
        self
    }

    /// The values of the `crisol.job` record.
    pub fn values(&self) -> FieldValues {
        let mut values = FieldValues::new()
            .with("handler", self.handler.as_str())
            .with("name", self.name.as_deref().unwrap_or(&self.handler))
            .with("arguments", Value::Json(self.arguments.clone()))
            .with("priority", self.priority)
            .with("max_attempts", self.max_attempts);
        if let Some(moment) = self.scheduled_at {
            values = values.with("date_scheduled", Value::DateTime(moment));
        }
        if let Some(cron_id) = self.cron_id {
            values = values.with("cron_id", cron_id);
        }
        if let Some(user_id) = self.user_id {
            values = values.with("user_id", user_id);
        }
        values
    }
}
