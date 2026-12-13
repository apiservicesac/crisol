use crisol_macros::model;

#[model(name = "test.company", description = "Company")]
pub struct Company {
    #[field(required)]
    pub name: String,
}
