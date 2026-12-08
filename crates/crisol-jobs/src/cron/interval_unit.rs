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
            "minutes" => Ok(Self::Minutes),
            "hours" => Ok(Self::Hours),
            "days" => Ok(Self::Days),
            "weeks" => Ok(Self::Weeks),
            "months" => Ok(Self::Months),
            other => Err(JobsError::UnknownIntervalUnit(other.to_owned())),
        }
    }
}
