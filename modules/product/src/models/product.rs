use crisol_core::typed::{Many2many, Many2one};
use crisol_macros::{methods, model};
use crisol_orm::{ComputeArguments, Environment, OrmError, RecordSet};
use serde_json::{Value as Json, json};

use super::{Template, TemplateAttributeValue};
use crate::services::VariantPrices;

#[model(
    name = "product.product",
    description = "Product Variant",
    order = "default_code, name, id",
    inherits = (Template::NAME, "product_tmpl_id")
)]
pub struct Product {
    pub id: i64,
    #[field(string = "Product Template", required, index, on_delete = "cascade")]
    pub product_tmpl_id: Many2one<Template>,
    #[field(string = "Internal Reference", index)]
    pub default_code: Option<String>,
    #[field(string = "Barcode", copy = false, index)]
    pub barcode: Option<String>,
    #[field(string = "Active", default = true)]
    pub active: bool,
    #[field(
        string = "Attribute Values",
        relation = "product_variant_combination",
        column = "product_product_id",
        comodel_column = "product_template_attribute_value_id"
    )]
    pub product_template_attribute_value_ids: Many2many<TemplateAttributeValue>,
    #[field(
        string = "Combination Indices",
        help = "The ids of the attribute values of the variant, sorted, to find it again",
        index
    )]
    pub combination_indices: Option<String>,
    #[field(
        string = "Variant Price Extra",
        help = "This is the sum of the extra price of all attributes",
        compute = "compute_price_extra",
        depends = ["product_template_attribute_value_ids"]
    )]
    pub price_extra: f64,
    #[field(
        string = "Sales Price",
        help = "The sale price is managed from the product template. Click on the 'Configure Variants' button to set the extra attribute prices.",
        compute = "compute_lst_price",
        depends = ["list_price", "product_template_attribute_value_ids"]
    )]
    pub lst_price: f64,
}

#[methods]
impl Product {
    #[api(private)]
    async fn compute_price_extra(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let extras =
            VariantPrices::extras(environment, ComputeArguments::records(&arguments)).await?;
        Ok(Json::Array(
            extras.into_iter().map(|extra| json!(extra)).collect(),
        ))
    }

    #[api(private)]
    async fn compute_lst_price(
        environment: &mut Environment,
        records: RecordSet,
        arguments: Json,
    ) -> Result<Json, OrmError> {
        let _ = records;
        let rows = ComputeArguments::records(&arguments);
        let extras = VariantPrices::extras(environment, rows).await?;
        Ok(Json::Array(
            rows.iter()
                .zip(extras)
                .map(|(row, extra)| {
                    json!(
                        row.get("list_price")
                            .and_then(Json::as_f64)
                            .unwrap_or_default()
                            + extra
                    )
                })
                .collect(),
        ))
    }
}
