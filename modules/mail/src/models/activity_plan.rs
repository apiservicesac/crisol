use crisol_core::typed::{Many2one, One2many};
use crisol_macros::model;
use crisol_module_base::models::Company;

use super::ActivityPlanTemplate;

#[model(
    name = "mail.activity.plan",
    description = "Activity Plan",
    order = "id desc"
)]
pub struct ActivityPlan {
    pub id: i64,
    #[field(string = "Name", required, translate)]
    pub name: String,
    #[field(string = "Active", default = true)]
    pub active: bool,
    #[field(string = "Company", default = company(), on_delete = "cascade")]
    pub company_id: Option<Many2one<Company>>,
    #[field(
        string = "Applies to",
        help = "Specify a model if the plan should only be available for it; leave empty for every document",
        index
    )]
    pub res_model: Option<String>,
    #[field(string = "Activities", inverse = "plan_id")]
    pub template_ids: One2many<ActivityPlanTemplate>,
}
