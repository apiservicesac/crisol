use crisol_core::typed::{Many2many, Many2one, One2many};
use crisol_macros::model;

use super::{Attribute, AttributeValue, Template, TemplateAttributeValue};

#[model(
    name = "product.template.attribute.line",
    description = "Product Template Attribute Line",
    order = "sequence, attribute_id, id",
    rec_name = "attribute_id"
)]
pub struct TemplateAttributeLine {
    pub id: i64,
    #[field(string = "Active", default = true)]
    pub active: bool,
    #[field(string = "Product Template", required, index, on_delete = "cascade")]
    pub product_tmpl_id: Many2one<Template>,
    #[field(string = "Sequence", default = 10)]
    pub sequence: i64,
    #[field(string = "Attribute", required, index, on_delete = "restrict")]
    pub attribute_id: Many2one<Attribute>,
    #[field(
        string = "Values",
        relation = "product_attribute_value_product_template_attribute_line_rel",
        column = "product_template_attribute_line_id",
        comodel_column = "product_attribute_value_id"
    )]
    pub value_ids: Many2many<AttributeValue>,
    #[field(string = "Product Attribute Values", inverse = "attribute_line_id")]
    pub product_template_value_ids: One2many<TemplateAttributeValue>,
}
