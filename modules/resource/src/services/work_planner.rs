use chrono::{DateTime, Duration, Utc};
use crisol_orm::{Environment, OrmError};

use super::WorkIntervals;

pub struct WorkPlanner;

impl WorkPlanner {
    const WINDOW_DAYS: i64 = 14;
    const MAX_WINDOWS: i64 = 52;

    pub async fn plan_hours(
        environment: &mut Environment,
        calendar_id: i64,
        start: DateTime<Utc>,
        hours: f64,
        resource_id: Option<i64>,
    ) -> Result<Option<DateTime<Utc>>, OrmError> {
        let mut left = Duration::milliseconds((hours * 3_600_000.0).round() as i64);
        if left <= Duration::zero() {
            return Ok(Some(start));
        }
        let mut from = start;
        for _ in 0..Self::MAX_WINDOWS {
            let to = from + Duration::days(Self::WINDOW_DAYS);
            for (slot_from, slot_to) in
                WorkIntervals::of(environment, calendar_id, from, to, resource_id).await?
            {
                let length = slot_to - slot_from;
                if length >= left {
                    return Ok(Some(slot_from + left));
                }
                left -= length;
            }
            from = to;
        }
        Ok(None)
    }

    pub async fn plan_days(
        environment: &mut Environment,
        calendar_id: i64,
        start: DateTime<Utc>,
        days: i64,
        resource_id: Option<i64>,
    ) -> Result<Option<DateTime<Utc>>, OrmError> {
        if days <= 0 {
            return Ok(Some(start));
        }
        let mut seen = 0;
        let mut last_day = None;
        let mut from = start;
        for _ in 0..Self::MAX_WINDOWS {
            let to = from + Duration::days(Self::WINDOW_DAYS);
            for (_, slot_to) in
                WorkIntervals::of(environment, calendar_id, from, to, resource_id).await?
            {
                let day = slot_to.date_naive();
                if last_day != Some(day) {
                    seen += 1;
                    last_day = Some(day);
                }
                if seen == days {
                    let mut end = slot_to;
                    for (_, later_to) in WorkIntervals::of(
                        environment,
                        calendar_id,
                        slot_to,
                        slot_to + Duration::days(1),
                        resource_id,
                    )
                    .await?
                    {
                        if later_to.date_naive() == day {
                            end = later_to;
                        }
                    }
                    return Ok(Some(end));
                }
            }
            from = to;
        }
        Ok(None)
    }
}
