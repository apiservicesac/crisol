use crisol_core::typed::Many2one;
use crisol_macros::model;
use crisol_module_base::models::{Country, CountryState};

#[model(name = "res.city", description = "City", order = "name, id")]
pub struct City {
    pub id: i64,
    #[field(string = "Name", required, translate, index)]
    pub name: String,
    #[field(string = "Zip")]
    pub zipcode: Option<String>,
    #[field(string = "Country", required, index, on_delete = "cascade")]
    pub country_id: Many2one<Country>,
    #[field(string = "State", on_delete = "set_null")]
    pub state_id: Option<Many2one<CountryState>>,
}
