use chrono::{DateTime, Utc};
use crisol_core::typed::Many2one;
use crisol_macros::model;
use crisol_module_base::models::Company;

use super::{Calendar, Resource};

#[model(
    name = "resource.calendar.leaves",
    description = "Resource Time Off Detail",
    order = "date_from, id"
)]
pub struct CalendarLeave {
    pub id: i64,
    #[field(string = "Reason")]
    pub name: Option<String>,
    #[field(string = "Company", default = company(), on_delete = "cascade")]
    pub company_id: Option<Many2one<Company>>,
    #[field(string = "Working Hours", index, on_delete = "cascade")]
    pub calendar_id: Option<Many2one<Calendar>>,
    #[field(string = "Start Date", required)]
    pub date_from: DateTime<Utc>,
    #[field(string = "End Date", required)]
    pub date_to: DateTime<Utc>,
    #[field(
        string = "Resource",
        help = "If empty, this is a generic time off for the company. If a resource is set, the time off is only for this resource",
        index,
        on_delete = "cascade"
    )]
    pub resource_id: Option<Many2one<Resource>>,
    #[field(
        string = "Time Type",
        selection = [("leave", "Time Off"), ("other", "Other")],
        default = "leave",
        help = "Whether this should be computed as a time off or as work time (eg: formation)"
    )]
    pub time_type: Option<String>,
}
