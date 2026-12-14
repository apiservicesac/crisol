use crisol_core::typed::{Many2one, One2many};
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use super::{AnalyticAccount, AnalyticApplicability};
use crate::services::PlanApplicability;

#[model(
    name = "account.analytic.plan",
    description = "Analytic Plans",
    order = "sequence asc, id",
    rec_name = "complete_name",
    parent_store
)]
pub struct AnalyticPlan {
    pub id: i64,
    #[field(string = "Name", required, translate)]
    pub name: String,
    #[field(string = "Description")]
    pub description: Option<String>,
    #[field(string = "Parent", index, on_delete = "cascade")]
    pub parent_id: Many2one<Self>,
    #[field(string = "Root", readonly, index)]
    pub root_id: Many2one<Self>,
    #[field(string = "Childrens", inverse = "parent_id")]
    pub children_ids: One2many<Self>,
    #[field(string = "Complete Name", readonly, translate, index)]
    pub complete_name: Option<String>,
    #[field(string = "Accounts", inverse = "plan_id")]
    pub account_ids: One2many<AnalyticAccount>,
    #[field(string = "Color", default = 0)]
    pub color: i64,
    #[field(string = "Sequence", default = 10)]
    pub sequence: i64,
    #[field(
        string = "Default Applicability",
        selection = [("optional", "Optional"), ("mandatory", "Mandatory"), ("unavailable", "Unavailable")],
        default = "optional",
        required
    )]
    pub default_applicability: String,
    #[field(string = "Applicability", inverse = "analytic_plan_id")]
    pub applicability_ids: One2many<AnalyticApplicability>,
}

#[methods]
impl AnalyticPlan {
    #[api(
        read,
        description = "Whether each plan is optional, mandatory or unavailable for a business domain and a company"
    )]
    async fn get_applicability(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let domain = arguments
            .get("business_domain")
            .and_then(Json::as_str)
            .unwrap_or("general")
            .to_owned();
        let company = arguments.get("company_id").and_then(Json::as_i64);
        let mut applicabilities = Vec::new();
        for plan in records.ids().to_vec() {
            let applicability = PlanApplicability::of(environment, plan, &domain, company).await?;
            applicabilities.push(json!({"id": plan, "applicability": applicability}));
        }
        Ok(Json::Array(applicabilities))
    }
}
