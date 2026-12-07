use crisol_core::typed::Many2one;
use crisol_macros::model;

use super::Company;

/// A customer of the sales example.
#[model(name = "res.partner", description = "Contact", order = "name")]
pub struct Partner {
    #[field(required)]
    pub name: String,
    pub city: Option<String>,
    #[field(default = true)]
    pub active: bool,
    pub company_id: Option<Many2one<Company>>,
}
