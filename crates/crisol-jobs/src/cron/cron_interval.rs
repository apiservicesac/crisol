use chrono::{DateTime, Months, TimeDelta, Utc};

use crate::IntervalUnit;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CronInterval {
    pub number: i64,
    pub unit: IntervalUnit,
}

impl CronInterval {
    pub fn new(number: i64, unit: IntervalUnit) -> Self {
        Self {
            number: number.max(1),
            unit,
        }
    }

    pub fn next_call(&self, nextcall: DateTime<Utc>, now: DateTime<Utc>) -> DateTime<Utc> {
        if nextcall > now {
            return nextcall;
        }
        let Some(length) = self.fixed_length() else {
            let mut next = nextcall;
            while next <= now {
                next = self.add_months(next).unwrap_or(now + TimeDelta::days(1));
            }
            return next;
        };
        let steps = (now - nextcall).num_milliseconds() / length.num_milliseconds() + 1;
        i32::try_from(steps)
            .ok()
            .and_then(|steps| length.checked_mul(steps))
            .and_then(|advance| nextcall.checked_add_signed(advance))
            .or_else(|| now.checked_add_signed(length))
            .unwrap_or(DateTime::<Utc>::MAX_UTC)
    }

    fn fixed_length(&self) -> Option<TimeDelta> {
        let minutes_per_unit = match self.unit {
            IntervalUnit::Minutes => 1,
            IntervalUnit::Hours => 60,
            IntervalUnit::Days => 24 * 60,
            IntervalUnit::Weeks => 7 * 24 * 60,
            IntervalUnit::Months => return None,
        };
        let minutes = self.number.saturating_mul(minutes_per_unit);
        Some(TimeDelta::try_minutes(minutes).unwrap_or(TimeDelta::MAX))
    }

    fn add_months(&self, moment: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let months = u32::try_from(self.number).ok()?;
        moment.checked_add_months(Months::new(months))
    }
}
