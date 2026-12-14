use crisol_core::typed::Many2one;
use crisol_macros::{methods, model};
use crisol_module_base::models::{Company, Partner, PartnerCategory};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use super::AnalyticMixin;
use crate::services::DistributionModels;

#[model(
    name = "account.analytic.distribution.model",
    description = "Analytic Distribution Model",
    inherit = AnalyticMixin::NAME,
    order = "sequence, id desc",
)]
pub struct DistributionModel {
    pub id: i64,
    #[field(string = "Sequence", default = 10)]
    pub sequence: i64,
    #[field(
        string = "Partner",
        on_delete = "cascade",
        help = "Select a partner for which the analytic distribution will be used (e.g. create new customer invoice or Sales order if we select this partner, it will automatically take this as an analytic account)"
    )]
    pub partner_id: Option<Many2one<Partner>>,
    #[field(
        string = "Partner Category",
        on_delete = "cascade",
        help = "Select a partner category for which the analytic distribution will be used (e.g. create new customer invoice or Sales order if we select this partner, it will automatically take this as an analytic account)"
    )]
    pub partner_category_id: Option<Many2one<PartnerCategory>>,
    #[field(
        string = "Company",
        default = company(),
        on_delete = "cascade",
        help = "Select a company for which the analytic distribution will be used (e.g. create new customer invoice or Sales order if we select this company, it will automatically take this as an analytic account)"
    )]
    pub company_id: Option<Many2one<Company>>,
}

#[methods]
impl DistributionModel {
    #[api(
        read,
        description = "The analytic distribution the models give to a partner in a company"
    )]
    async fn get_distribution(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let partner = arguments.get("partner_id").and_then(Json::as_i64);
        let company = arguments
            .get("company_id")
            .and_then(Json::as_i64)
            .or_else(|| environment.context().company_id());
        DistributionModels::distribution(environment, partner, company).await
    }
}
