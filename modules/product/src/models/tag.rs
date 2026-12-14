use crisol_macros::model;

#[model(
    name = "product.tag",
    description = "Product Tag",
    order = "sequence, name, id",
    unique = "name"
)]
pub struct Tag {
    pub id: i64,
    #[field(string = "Name", required, translate)]
    pub name: String,
    #[field(string = "Sequence", default = 10)]
    pub sequence: i64,
    #[field(string = "Color", default = 0)]
    pub color: i64,
}
