use crisol_core::typed::Many2one;
use crisol_macros::model;

use super::Attribute;

#[model(
    name = "product.attribute.value",
    description = "Attribute Value",
    order = "attribute_id, sequence, id",
    unique = "name, attribute_id"
)]
pub struct AttributeValue {
    pub id: i64,
    #[field(string = "Value", required, translate)]
    pub name: String,
    #[field(string = "Sequence", default = 10, index)]
    pub sequence: i64,
    #[field(string = "Attribute", required, index, on_delete = "cascade")]
    pub attribute_id: Many2one<Attribute>,
    #[field(
        string = "Color",
        help = "Here you can set a specific HTML color index (e.g. #ff0000) to display the color if the attribute type is 'Color'."
    )]
    pub html_color: Option<String>,
    #[field(
        string = "Is custom value",
        help = "Allow customers to set their own value"
    )]
    pub is_custom: bool,
    #[field(string = "Default Extra Price", digits = (16, 2), default = 0.0)]
    pub default_extra_price: f64,
    #[field(string = "Active", default = true)]
    pub active: bool,
}
