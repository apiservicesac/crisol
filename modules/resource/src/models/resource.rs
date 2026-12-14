use crisol_core::typed::Many2one;
use crisol_macros::model;
use crisol_module_base::models::{Company, User};

use super::Calendar;

#[model(
    name = "resource.resource",
    description = "Resources",
    order = "name, id"
)]
pub struct Resource {
    pub id: i64,
    #[field(string = "Name", required)]
    pub name: String,
    #[field(
        string = "Active",
        default = true,
        help = "If the active field is set to False, it will allow you to hide the resource record without removing it."
    )]
    pub active: bool,
    #[field(string = "Company", default = company(), on_delete = "set_null")]
    pub company_id: Option<Many2one<Company>>,
    #[field(
        string = "Type",
        selection = [("user", "Human"), ("material", "Material")],
        default = "user",
        required
    )]
    pub resource_type: String,
    #[field(
        string = "User",
        help = "Related user name for the resource to manage its access.",
        on_delete = "set_null"
    )]
    pub user_id: Option<Many2one<User>>,
    #[field(
        string = "Efficiency Factor",
        help = "This field is used to calculate the expected duration of a work order at this work center. For example, if a work order takes one hour and the efficiency factor is 100%, then the expected duration will be one hour. If the efficiency factor is 200%, however the expected duration will be 30 minutes.",
        default = 100.0,
        required,
        digits = (16, 2)
    )]
    pub time_efficiency: f64,
    #[field(
        string = "Working Time",
        help = "Define the working schedule of the resource. If not set, the resource will have fully flexible working hours.",
        on_delete = "set_null"
    )]
    pub calendar_id: Option<Many2one<Calendar>>,
    #[field(string = "Timezone", help = "This field is used in order to define in which timezone the resources will work.", default = tz(), required)]
    pub tz: String,
}
