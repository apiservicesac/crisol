use crisol_core::typed::Many2one;
use crisol_macros::model;

use crate::models::ReflectedField;

/// `ir.model.fields.selection`: one record per option of a selection
/// field; `name` is the translatable label of the option.
#[model(
    name = "ir.model.fields.selection",
    description = "Fields Selection",
    order = "sequence, id",
    unique = "field_id, value"
)]
pub struct ReflectedSelection {
    pub id: i64,
    #[field(
        string = "Field",
        help = "Selection field of the option",
        required,
        on_delete = "cascade"
    )]
    pub field_id: Many2one<ReflectedField>,
    #[field(string = "Value", help = "Stored value", required)]
    pub value: String,
    #[field(string = "Name", help = "Label of the option", required, translate)]
    pub name: String,
    #[field(
        string = "Sequence",
        help = "Position among the options",
        default = 1000
    )]
    pub sequence: i64,
}
