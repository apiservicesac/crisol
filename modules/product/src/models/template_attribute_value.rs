use crisol_core::typed::Many2one;
use crisol_macros::model;

use super::{Attribute, AttributeValue, Template, TemplateAttributeLine};

#[model(
    name = "product.template.attribute.value",
    description = "Product Template Attribute Value",
    order = "attribute_line_id, id",
    rec_name = "name",
    unique = "attribute_line_id, product_attribute_value_id"
)]
pub struct TemplateAttributeValue {
    pub id: i64,
    #[field(string = "Active", default = true)]
    pub ptav_active: bool,
    #[field(string = "Attribute Value", required, index, on_delete = "cascade")]
    pub product_attribute_value_id: Many2one<AttributeValue>,
    #[field(string = "Value", related = "product_attribute_value_id.name")]
    pub name: Option<String>,
    #[field(string = "Attribute Line", required, index, on_delete = "cascade")]
    pub attribute_line_id: Many2one<TemplateAttributeLine>,
    #[field(string = "Extra Price", digits = (16, 2), default = 0.0, help = "Extra price for the variant with this attribute value on sale price. eg. 200 price extra, 1000 + 200 = 1200.")]
    pub price_extra: f64,
    #[field(
        string = "Product Template",
        related = "attribute_line_id.product_tmpl_id",
        store,
        index
    )]
    pub product_tmpl_id: Option<Many2one<Template>>,
    #[field(
        string = "Attribute",
        related = "attribute_line_id.attribute_id",
        store,
        index
    )]
    pub attribute_id: Option<Many2one<Attribute>>,
}
