use crisol_core::typed::Many2one;
use crisol_macros::model;

use super::Country;

/// `res.country.state`: subdivisions of a country, such as states,
/// departments, regions or provinces, with the codes Odoo gives them.
#[model(
    name = "res.country.state",
    description = "Country state",
    order = "country_id, code",
    unique = "country_id, code"
)]
pub struct CountryState {
    pub id: i64,
    #[field(
        string = "Country",
        help = "Country the state belongs to",
        required,
        on_delete = "cascade"
    )]
    pub country_id: Many2one<Country>,
    #[field(
        string = "State Name",
        help = "Administrative divisions of a country. E.g. Fed. State, Department, Canton",
        required,
        translate
    )]
    pub name: String,
    #[field(
        string = "State Code",
        help = "The state code.",
        required
    )]
    pub code: String,
}
