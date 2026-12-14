use crisol_core::typed::One2many;
use crisol_macros::model;

use super::AttributeValue;

#[model(
    name = "product.attribute",
    description = "Product Attribute",
    order = "sequence, id"
)]
pub struct Attribute {
    pub id: i64,
    #[field(string = "Attribute", required, translate)]
    pub name: String,
    #[field(string = "Sequence", default = 20, index)]
    pub sequence: i64,
    #[field(string = "Values", inverse = "attribute_id")]
    pub value_ids: One2many<AttributeValue>,
    #[field(
        string = "Display Type",
        selection = [("radio", "Radio"), ("pills", "Pills"), ("select", "Select"), ("color", "Color"), ("multi", "Multi-checkbox")],
        default = "radio",
        required
    )]
    pub display_type: String,
    #[field(
        string = "Variant Creation",
        selection = [("always", "Instantly"), ("dynamic", "Dynamically"), ("no_variant", "Never")],
        default = "always",
        required,
        help = "- Instantly: All possible variants are created as soon as the attribute and its values are added to a product.\n- Dynamically: Each variant is created only when its corresponding attributes and values are added to a sales order.\n- Never: Variants are never created for the attribute."
    )]
    pub create_variant: String,
    #[field(string = "Active", default = true)]
    pub active: bool,
}
