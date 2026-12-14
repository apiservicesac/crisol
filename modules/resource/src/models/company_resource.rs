use crisol_core::typed::Many2one;
use crisol_macros::extend;
use crisol_module_base::models::Company;

use super::Calendar;

#[extend(model = Company::NAME)]
pub struct CompanyResource {
    #[field(string = "Default Working Hours", on_delete = "restrict")]
    pub resource_calendar_id: Option<Many2one<Calendar>>,
}
