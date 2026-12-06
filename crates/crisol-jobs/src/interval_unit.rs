use crate::JobsError;

/// `ir.cron.interval_type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntervalUnit {
    Minutes,
    Hours,
    Days,
    Weeks,
    Months,
}

impl IntervalUnit {
    pub fn from_name(name: &str) -> Result<Self, JobsError> {
        match name {
            "minutes" => Ok(IntervalUnit::Minutes),
            "hours" => Ok(IntervalUnit::Hours),
            "days" => Ok(IntervalUnit::Days),
            "weeks" => Ok(IntervalUnit::Weeks),
            "months" => Ok(IntervalUnit::Months),
            other => Err(JobsError::UnknownIntervalUnit(other.to_owned())),
        }
    }
}
