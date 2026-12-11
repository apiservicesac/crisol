use crisol_macros::model;

#[model(name = "res.company", description = "Company")]
pub struct Company {
    #[field(required)]
    pub name: String,
}
