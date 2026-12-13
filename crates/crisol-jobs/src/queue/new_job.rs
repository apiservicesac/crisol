use chrono::{DateTime, Utc};
use crisol_core::{FieldValues, Value};

use crate::{Job, RetryPolicy};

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
    pub(crate) const DEFAULT_PRIORITY: i64 = 10;
    pub(crate) const DEFAULT_MAX_ATTEMPTS: i64 = RetryPolicy::JOBS.attempts();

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

    pub fn named(mut self, name: &str) -> Self {
        self.name = Some(name.to_owned());
        self
    }

    pub fn arguments(mut self, arguments: serde_json::Value) -> Self {
        self.arguments = arguments;
        self
    }

    pub fn priority(mut self, priority: i64) -> Self {
        self.priority = priority;
        self
    }

    pub fn scheduled_at(mut self, moment: DateTime<Utc>) -> Self {
        self.scheduled_at = Some(moment);
        self
    }

    pub fn max_attempts(mut self, attempts: i64) -> Self {
        self.max_attempts = attempts.max(1);
        self
    }

    pub(crate) fn for_cron(mut self, cron_id: i64) -> Self {
        self.cron_id = Some(cron_id);
        self
    }

    pub fn run_as(mut self, user_id: i64) -> Self {
        self.user_id = Some(user_id);
        self
    }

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
            values = values.with(Job::USER_ID, user_id);
        }
        values
    }
}
