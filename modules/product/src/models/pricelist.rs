use crisol_core::typed::{Many2one, One2many};
use crisol_macros::{methods, model};
use crisol_module_base::models::{Company, Currency};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use super::PricelistItem;
use crate::services::PricelistEngine;

#[model(
    name = "product.pricelist",
    description = "Pricelist",
    order = "sequence, id",
    company = "company_id"
)]
pub struct Pricelist {
    pub id: i64,
    #[field(string = "Pricelist Name", required, translate)]
    pub name: String,
    #[field(
        string = "Active",
        default = true,
        help = "If unchecked, it will allow you to hide the pricelist without removing it."
    )]
    pub active: bool,
    #[field(string = "Sequence", default = 16)]
    pub sequence: i64,
    #[field(string = "Currency", required, on_delete = "restrict")]
    pub currency_id: Many2one<Currency>,
    #[field(string = "Company", index, on_delete = "set_null")]
    pub company_id: Option<Many2one<Company>>,
    #[field(string = "Pricelist Rules", inverse = "pricelist_id")]
    pub item_ids: One2many<PricelistItem>,
}

#[methods]
impl Pricelist {
    #[api(
        read,
        description = "The price of a product for a quantity on a date with this pricelist"
    )]
    async fn get_product_price(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let pricelist = records.ids().first().copied().unwrap_or_default();
        let product = arguments
            .get("product_id")
            .and_then(Json::as_i64)
            .unwrap_or_default();
        let quantity = arguments
            .get("quantity")
            .and_then(Json::as_f64)
            .unwrap_or(1.0);
        let date = arguments
            .get("date")
            .and_then(Json::as_str)
            .and_then(|text| chrono::NaiveDate::parse_from_str(text, "%Y-%m-%d").ok())
            .unwrap_or_else(|| chrono::Utc::now().date_naive());
        Ok(json!(
            PricelistEngine::price(environment, pricelist, product, quantity, date).await?
        ))
    }
}
