use chrono::{DateTime, Utc};
use crisol_core::{Domain, FieldKind, Value};
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{Environment, OrmError, SearchOptions};
use serde_json::json;
use sqlx::Row;

use crate::models::CalendarLeave;

pub type WorkInterval = (DateTime<Utc>, DateTime<Utc>);

pub struct WorkIntervals;

impl WorkIntervals {
    const LUNCH: &'static str = "lunch";
    const LEAVE: &'static str = "leave";

    pub async fn of(
        environment: &mut Environment,
        calendar_id: i64,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
        resource_id: Option<i64>,
    ) -> Result<Vec<WorkInterval>, OrmError> {
        if end <= start {
            return Ok(Vec::new());
        }
        let slots = Self::attendances(environment, calendar_id, start, end).await?;
        let leaves = Self::leaves(environment, calendar_id, start, end, resource_id).await?;
        let clipped: Vec<WorkInterval> = slots
            .into_iter()
            .filter_map(|(from, to)| {
                let (from, to) = (from.max(start), to.min(end));
                (from < to).then_some((from, to))
            })
            .collect();
        Ok(Self::subtract(clipped, &leaves))
    }

    pub fn hours(intervals: &[WorkInterval]) -> f64 {
        let seconds: i64 = intervals
            .iter()
            .map(|(from, to)| (*to - *from).num_seconds())
            .sum();
        (seconds as f64 / 3600.0 * 100.0).round() / 100.0
    }

    async fn attendances(
        environment: &mut Environment,
        calendar_id: i64,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Result<Vec<WorkInterval>, OrmError> {
        let mut parameters = SqlParameters::new();
        let calendar = parameters.push_integer(calendar_id);
        let from = parameters.push_value(&FieldKind::DateTime, &Value::DateTime(start))?;
        let to = parameters.push_value(&FieldKind::DateTime, &Value::DateTime(end))?;
        let lunch = parameters.push_text(Self::LUNCH);
        let sql = format!(
            "SELECT (series.day + make_interval(secs => attendance.hour_from * 3600)) AT TIME ZONE COALESCE(NULLIF(calendar.tz, ''), 'UTC'), \
                    (series.day + make_interval(secs => attendance.hour_to * 3600)) AT TIME ZONE COALESCE(NULLIF(calendar.tz, ''), 'UTC') \
             FROM resource_calendar calendar \
             JOIN resource_calendar_attendance attendance ON attendance.calendar_id = calendar.id \
             CROSS JOIN LATERAL generate_series( \
                 (({from} AT TIME ZONE COALESCE(NULLIF(calendar.tz, ''), 'UTC'))::date - 1)::timestamp, \
                 (({to} AT TIME ZONE COALESCE(NULLIF(calendar.tz, ''), 'UTC'))::date + 1)::timestamp, \
                 interval '1 day') AS series(day) \
             WHERE calendar.id = {calendar} \
               AND attendance.day_period <> {lunch} \
               AND attendance.dayofweek::int = extract(isodow FROM series.day)::int - 1 \
               AND (attendance.date_from IS NULL OR series.day::date >= attendance.date_from) \
               AND (attendance.date_to IS NULL OR series.day::date <= attendance.date_to) \
             ORDER BY 1"
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        rows.iter()
            .map(|row| {
                Ok((
                    row.try_get::<DateTime<Utc>, _>(0)?,
                    row.try_get::<DateTime<Utc>, _>(1)?,
                ))
            })
            .collect()
    }

    async fn leaves(
        environment: &mut Environment,
        calendar_id: i64,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
        resource_id: Option<i64>,
    ) -> Result<Vec<WorkInterval>, OrmError> {
        let owner = match resource_id {
            Some(resource) => Domain::equal("resource_id", json!(false))
                .or(Domain::equal("resource_id", json!(resource))),
            None => Domain::equal("resource_id", json!(false)),
        };
        let domain = Domain::equal("calendar_id", json!(calendar_id))
            .and(owner)
            .and(Domain::equal("time_type", json!(Self::LEAVE)))
            .and(Domain::condition(
                "date_from",
                crisol_core::DomainOperator::Less,
                json!(end.to_rfc3339()),
            ))
            .and(Domain::condition(
                "date_to",
                crisol_core::DomainOperator::Greater,
                json!(start.to_rfc3339()),
            ));
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .search_read(
                        CalendarLeave::NAME,
                        &domain,
                        &["date_from", "date_to"],
                        &SearchOptions::new(),
                    )
                    .await
            })
            .await?;
        Ok(rows
            .iter()
            .filter_map(|row| match (row.get("date_from"), row.get("date_to")) {
                (Some(Value::DateTime(from)), Some(Value::DateTime(to))) => Some((*from, *to)),
                _ => None,
            })
            .collect())
    }

    fn subtract(intervals: Vec<WorkInterval>, leaves: &[WorkInterval]) -> Vec<WorkInterval> {
        let mut remaining = intervals;
        for (leave_from, leave_to) in leaves {
            remaining = remaining
                .into_iter()
                .flat_map(|(from, to)| {
                    let mut pieces = Vec::with_capacity(2);
                    if *leave_to <= from || *leave_from >= to {
                        pieces.push((from, to));
                    } else {
                        if *leave_from > from {
                            pieces.push((from, *leave_from));
                        }
                        if *leave_to < to {
                            pieces.push((*leave_to, to));
                        }
                    }
                    pieces
                })
                .collect();
        }
        remaining
    }
}
