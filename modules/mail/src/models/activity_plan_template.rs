use crisol_core::typed::{Html, Many2one};
use crisol_macros::model;
use crisol_module_base::models::User;

use super::{ActivityPlan, ActivityType};

#[model(
    name = "mail.activity.plan.template",
    description = "Activity plan template",
    order = "sequence, id"
)]
pub struct ActivityPlanTemplate {
    pub id: i64,
    #[field(string = "Plan", required, index, on_delete = "cascade")]
    pub plan_id: Many2one<ActivityPlan>,
    #[field(string = "Sequence", default = 10)]
    pub sequence: i64,
    #[field(string = "Activity Type", required, on_delete = "restrict")]
    pub activity_type_id: Many2one<ActivityType>,
    #[field(string = "Summary")]
    pub summary: Option<String>,
    #[field(
        string = "Assignment",
        selection = [("on_demand", "Ask at launch"), ("other", "Default user")],
        default = "on_demand",
        required
    )]
    pub responsible_type: String,
    #[field(string = "Assigned to", on_delete = "set_null")]
    pub responsible_id: Option<Many2one<User>>,
    #[field(string = "Note")]
    pub note: Option<Html>,
    #[field(string = "Interval", default = 0)]
    pub delay_count: i64,
    #[field(
        string = "Delay units",
        selection = [("days", "days"), ("weeks", "weeks"), ("months", "months")],
        default = "days",
        required
    )]
    pub delay_unit: String,
    #[field(
        string = "Trigger",
        selection = [("before_plan_date", "Before Plan Date"), ("after_plan_date", "After Plan Date")],
        default = "before_plan_date",
        required
    )]
    pub delay_from: String,
}
