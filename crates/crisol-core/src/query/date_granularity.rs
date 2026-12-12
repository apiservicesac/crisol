use chrono::{Months, NaiveDate};

use crate::{CrisolError, ServerDateFormat};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateGranularity {
    Day,
    Month,
    Year,
}

impl DateGranularity {
    pub fn parse(text: &str) -> Result<Self, CrisolError> {
        match text {
            "day" => Ok(Self::Day),
            "month" => Ok(Self::Month),
            "year" => Ok(Self::Year),
            other => Err(CrisolError::InvalidGroupBy(format!(
                "`{other}` is not a period"
            ))),
        }
    }

    pub fn range(self, bucket: &str) -> Option<(NaiveDate, NaiveDate)> {
        let (first_day, months) = match self {
            Self::Day => {
                let day = NaiveDate::parse_from_str(bucket, ServerDateFormat::DATE).ok()?;
                return Some((day, day.succ_opt()?));
            }
            Self::Month => (format!("{bucket}-01"), 1),
            Self::Year => (format!("{bucket}-01-01"), 12),
        };
        let start = NaiveDate::parse_from_str(&first_day, ServerDateFormat::DATE).ok()?;
        Some((start, start.checked_add_months(Months::new(months))?))
    }
}
