use crisol_core::typed::Many2one;
use crisol_macros::model;
use crisol_module_base::models::Company;

use super::AnalyticPlan;

#[model(
    name = "account.analytic.applicability",
    description = "Analytic Plan's Applicabilities"
)]
pub struct AnalyticApplicability {
    pub id: i64,
    #[field(string = "Analytic Plan", required, index, on_delete = "cascade")]
    pub analytic_plan_id: Many2one<AnalyticPlan>,
    #[field(
        string = "Domain",
        selection = [("general", "Miscellaneous")],
        default = "general",
        required
    )]
    pub business_domain: String,
    #[field(
        string = "Applicability",
        selection = [("optional", "Optional"), ("mandatory", "Mandatory"), ("unavailable", "Unavailable")],
        required
    )]
    pub applicability: String,
    #[field(string = "Company", default = company())]
    pub company_id: Option<Many2one<Company>>,
}
