use crisol_macros::model;

/// The company of the sales example.
#[model(name = "res.company", description = "Company")]
pub struct Company {
    #[field(required)]
    pub name: String,
}
