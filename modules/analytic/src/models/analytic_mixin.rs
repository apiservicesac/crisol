use crisol_macros::model;

#[model(
    name = "analytic.mixin",
    description = "Analytic Mixin",
    abstract_model
)]
pub struct AnalyticMixin {
    pub id: i64,
    #[field(
        string = "Analytic Distribution",
        help = "The analytic accounts of the record and the percentage of its amount each one takes"
    )]
    pub analytic_distribution: Option<serde_json::Value>,
}
