use chrono::{Duration, Months, NaiveDate};

pub struct DigestPeriod;

impl DigestPeriod {
    pub const DAILY: &'static str = "daily";
    pub const WEEKLY: &'static str = "weekly";
    pub const MONTHLY: &'static str = "monthly";
    pub const QUARTERLY: &'static str = "quarterly";

    pub fn next_run(periodicity: &str, today: NaiveDate) -> NaiveDate {
        match periodicity {
            Self::WEEKLY => today + Duration::days(7),
            Self::MONTHLY => today.checked_add_months(Months::new(1)).unwrap_or(today),
            Self::QUARTERLY => today.checked_add_months(Months::new(3)).unwrap_or(today),
            _ => today + Duration::days(1),
        }
    }
}
