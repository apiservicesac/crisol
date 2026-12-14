use crisol_core::typed::{Many2one, One2many};
use crisol_macros::model;

#[model(
    name = "product.category",
    description = "Product Category",
    order = "complete_name, id",
    rec_name = "complete_name",
    parent_store
)]
pub struct Category {
    pub id: i64,
    #[field(string = "Name", required, translate, index)]
    pub name: String,
    #[field(
        string = "Complete Name",
        help = "The name with the names of its parents",
        readonly,
        translate,
        index
    )]
    pub complete_name: Option<String>,
    #[field(string = "Parent Category", index, on_delete = "cascade")]
    pub parent_id: Many2one<Self>,
    #[field(string = "Child Categories", inverse = "parent_id")]
    pub child_id: One2many<Self>,
}
