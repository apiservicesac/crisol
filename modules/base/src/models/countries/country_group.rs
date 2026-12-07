use crisol_core::typed::Many2many;
use crisol_macros::model;

use crate::models::Country;

/// `res.country.group`: named sets of countries, such as the European Union
/// or the Andean Community.
#[model(
    name = "res.country.group",
    description = "Country Group",
    order = "name"
)]
pub struct CountryGroup {
    pub id: i64,
    #[field(string = "Name", help = "Name of the group", required, translate)]
    pub name: String,
    #[field(string = "Code", help = "Short code of the group, e.g. EU")]
    pub code: Option<String>,
    #[field(
        string = "Countries",
        help = "Countries of the group",
        relation = "res_country_res_country_group_rel",
        column = "res_country_group_id",
        comodel_column = "res_country_id"
    )]
    pub country_ids: Many2many<Country>,
}
