use chrono::NaiveDate;
use crisol_core::typed::Many2one;
use crisol_macros::model;

use super::Calendar;

#[model(
    name = "resource.calendar.attendance",
    description = "Work Detail",
    order = "dayofweek, hour_from, id"
)]
pub struct CalendarAttendance {
    pub id: i64,
    #[field(string = "Name", required)]
    pub name: String,
    #[field(
        string = "Day of Week",
        selection = [
            ("0", "Monday"),
            ("1", "Tuesday"),
            ("2", "Wednesday"),
            ("3", "Thursday"),
            ("4", "Friday"),
            ("5", "Saturday"),
            ("6", "Sunday")
        ],
        required,
        default = "0",
        index
    )]
    pub dayofweek: String,
    #[field(string = "Starting Date")]
    pub date_from: Option<NaiveDate>,
    #[field(string = "End Date")]
    pub date_to: Option<NaiveDate>,
    #[field(string = "Work from", help = "Start and End time of working.", required, index, digits = (16, 2))]
    pub hour_from: f64,
    #[field(string = "Work to", required, digits = (16, 2))]
    pub hour_to: f64,
    #[field(
        string = "Day Period",
        selection = [("morning", "Morning"), ("lunch", "Break"), ("afternoon", "Afternoon"), ("full_day", "Full Day")],
        required,
        default = "morning"
    )]
    pub day_period: String,
    #[field(string = "Resource's Calendar", required, index, on_delete = "cascade")]
    pub calendar_id: Many2one<Calendar>,
}
