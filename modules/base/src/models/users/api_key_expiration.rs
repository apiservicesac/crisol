use chrono::{Duration, Utc};
use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};

pub struct ApiKeyExpiration;

impl FieldComputer for ApiKeyExpiration {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let days = record
            .get("duration")
            .and_then(Value::as_text)
            .and_then(|days| days.parse::<i64>().ok())
            .unwrap_or_default();
        Ok(match days {
            days if days < 0 => record
                .get("expiration_date")
                .cloned()
                .unwrap_or(Value::Null),
            0 => Value::Null,
            days => {
                let date = Utc::now().date_naive() + Duration::days(days);
                Value::DateTime(date.and_hms_opt(0, 0, 0).unwrap_or_default().and_utc())
            }
        })
    }
}
