use chrono::{DateTime, Utc};
use crisol_core::typed::{Many2one, One2many};
use crisol_macros::{methods, model};
use crisol_module_base::models::Company;
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use super::{CalendarAttendance, CalendarLeave};
use crate::services::{WorkIntervals, WorkPlanner};

#[model(
    name = "resource.calendar",
    description = "Resource Working Time",
    order = "name, id"
)]
pub struct Calendar {
    pub id: i64,
    #[field(string = "Name", required)]
    pub name: String,
    #[field(string = "Active", default = true)]
    pub active: bool,
    #[field(string = "Company", default = company(), on_delete = "set_null")]
    pub company_id: Option<Many2one<Company>>,
    #[field(string = "Working Time", inverse = "calendar_id")]
    pub attendance_ids: One2many<CalendarAttendance>,
    #[field(string = "Time Off", inverse = "calendar_id")]
    pub leave_ids: One2many<CalendarLeave>,
    #[field(
        string = "Average Hour per Day",
        help = "Average hours per day a resource is supposed to work with this calendar.",
        default = 8.0,
        digits = (16, 2)
    )]
    pub hours_per_day: f64,
    #[field(
        string = "Company Full Time",
        help = "Number of hours to work on the company schedule to be considered as fulltime.",
        default = 40.0,
        digits = (16, 2)
    )]
    pub full_time_required_hours: f64,
    #[field(
        string = "Timezone",
        help = "This field is used in order to define in which timezone the resources will work.",
        default = tz(),
        required
    )]
    pub tz: String,
}

#[methods]
impl Calendar {
    #[api(
        read,
        description = "Working hours of the schedule between two moments, time off excluded"
    )]
    async fn get_work_hours_count(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let calendar = records.ids().first().copied().unwrap_or_default();
        let start = Self::moment(&arguments, "start")?;
        let end = Self::moment(&arguments, "end")?;
        let resource = arguments.get("resource_id").and_then(Json::as_i64);
        let intervals = WorkIntervals::of(environment, calendar, start, end, resource).await?;
        Ok(json!(WorkIntervals::hours(&intervals)))
    }

    #[api(
        read,
        description = "The moment a number of working days (or hours) after a start ends"
    )]
    async fn plan_days(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let calendar = records.ids().first().copied().unwrap_or_default();
        let start = Self::moment(&arguments, "start")?;
        let resource = arguments.get("resource_id").and_then(Json::as_i64);
        let planned = match arguments.get("hours").and_then(Json::as_f64) {
            Some(hours) => {
                WorkPlanner::plan_hours(environment, calendar, start, hours, resource).await?
            }
            None => {
                let days = arguments.get("days").and_then(Json::as_i64).unwrap_or(1);
                WorkPlanner::plan_days(environment, calendar, start, days, resource).await?
            }
        };
        Ok(planned.map_or(Json::Bool(false), |moment| json!(moment.to_rfc3339())))
    }

    fn moment(arguments: &Json, key: &str) -> Result<DateTime<Utc>, OrmError> {
        arguments
            .get(key)
            .and_then(Json::as_str)
            .and_then(|text| DateTime::parse_from_rfc3339(text).ok())
            .map(|moment| moment.with_timezone(&Utc))
            .ok_or_else(|| {
                crisol_core::CrisolError::Validation(format!("`{key}` must be an RFC 3339 moment"))
                    .into()
            })
    }
}
