use chrono::{DateTime, Utc};
use crisol_core::typed::Many2one;
use crisol_macros::{methods, model};
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet};
use serde_json::Value as Json;

use crate::services::PricelistRuleText;
use crisol_module_base::models::Company;

use super::{Category, Pricelist, Product, Template};

#[model(
    name = "product.pricelist.item",
    description = "Pricelist Rule",
    order = "applied_on, min_quantity desc, categ_id desc, id desc"
)]
pub struct PricelistItem {
    pub id: i64,
    #[field(string = "Pricelist", required, index, on_delete = "cascade")]
    pub pricelist_id: Many2one<Pricelist>,
    #[field(string = "Company", related = "pricelist_id.company_id", store)]
    pub company_id: Option<Many2one<Company>>,
    #[field(
        string = "Apply On",
        selection = [("3_global", "All Products"), ("2_product_category", "Product Category"), ("1_product", "Product"), ("0_product_variant", "Product Variant")],
        default = "3_global",
        required
    )]
    pub applied_on: String,
    #[field(
        string = "Category",
        on_delete = "cascade",
        help = "Specify a product category if this rule only applies to products belonging to this category or its children categories. Keep empty otherwise."
    )]
    pub categ_id: Option<Many2one<Category>>,
    #[field(
        string = "Product",
        index,
        on_delete = "cascade",
        help = "Specify a template if this rule only applies to one product template. Keep empty otherwise."
    )]
    pub product_tmpl_id: Option<Many2one<Template>>,
    #[field(
        string = "Variant",
        index,
        on_delete = "cascade",
        help = "Specify a product if this rule only applies to one product. Keep empty otherwise."
    )]
    pub product_id: Option<Many2one<Product>>,
    #[field(string = "Min. Quantity", digits = (16, 2), default = 0.0, help = "For the rule to apply, bought/sold quantity must be greater than or equal to the minimum quantity specified in this field.\nExpressed in the default unit of measure of the product.")]
    pub min_quantity: f64,
    #[field(
        string = "Start Date",
        help = "Starting datetime for the pricelist item validation\nThe displayed value depends on the timezone set in your preferences."
    )]
    pub date_start: Option<DateTime<Utc>>,
    #[field(
        string = "End Date",
        help = "Ending datetime for the pricelist item validation\nThe displayed value depends on the timezone set in your preferences."
    )]
    pub date_end: Option<DateTime<Utc>>,
    #[field(
        string = "Price Type",
        selection = [("fixed", "Fixed Price"), ("percentage", "Discount"), ("formula", "Formula")],
        default = "fixed",
        required
    )]
    pub compute_price: String,
    #[field(string = "Fixed Price", digits = (16, 2), default = 0.0)]
    pub fixed_price: f64,
    #[field(string = "Percentage Price", digits = (16, 2), default = 0.0, help = "You can apply a mark-up on the cost")]
    pub percent_price: f64,
    #[field(
        string = "Based on",
        selection = [("list_price", "Sales Price"), ("standard_price", "Cost"), ("pricelist", "Other Pricelist")],
        default = "list_price",
        required,
        help = "Base price for computation.\nSales Price: The base price will be the Sales Price.\nCost Price: The base price will be the cost price.\nOther Pricelist: Computation of the base price based on another Pricelist."
    )]
    pub base: String,
    #[field(string = "Other Pricelist", on_delete = "set_null")]
    pub base_pricelist_id: Option<Many2one<Pricelist>>,
    #[field(string = "Price Discount", digits = (16, 2), default = 0.0, help = "You can apply a mark-up by setting a negative discount.")]
    pub price_discount: f64,
    #[field(string = "Extra Fee", digits = (16, 2), default = 0.0, help = "Specify the fixed amount to add or subtract (if negative) to the amount calculated with the discount.")]
    pub price_surcharge: f64,
    #[field(string = "Price Rounding", digits = (16, 2), default = 0.0, help = "Sets the price so that it is a multiple of this value.\nRounding is applied after the discount and before the surcharge.\nTo have prices that end in 9.99, round off to 10.00 and set an extra at -0.01")]
    pub price_round: f64,
    #[field(string = "Min. Price Margin", digits = (16, 2), default = 0.0, help = "Specify the minimum amount of margin over the base price.")]
    pub price_min_margin: f64,
    #[field(string = "Max. Price Margin", digits = (16, 2), default = 0.0, help = "Specify the maximum amount of margin over the base price.")]
    pub price_max_margin: f64,
    #[field(
        string = "Applied On",
        compute = "compute_name",
        depends = ["applied_on", "categ_id", "product_tmpl_id", "product_id"]
    )]
    pub name: Option<String>,
    #[field(
        string = "Price",
        compute = "compute_price_text",
        depends = ["compute_price", "fixed_price", "percent_price", "base", "price_discount", "price_surcharge", "pricelist_id"]
    )]
    pub price: Option<String>,
}

#[methods]
impl PricelistItem {
    #[api(private)]
    async fn compute_name(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let mut names = Vec::new();
        for rule in ComputeArguments::records(&arguments) {
            names.push(Json::String(
                PricelistRuleText::applies_to(environment, rule).await?,
            ));
        }
        Ok(Json::Array(names))
    }

    #[api(private)]
    async fn compute_price_text(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let mut prices = Vec::new();
        for rule in ComputeArguments::records(&arguments) {
            prices.push(Json::String(
                PricelistRuleText::price(environment, rule).await?,
            ));
        }
        Ok(Json::Array(prices))
    }
}
