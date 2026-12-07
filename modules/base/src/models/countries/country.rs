use crisol_core::typed::{Many2many, Many2one, One2many};
use crisol_macros::model;

use crate::models::{CountryGroup, CountryState, Currency};

/// `res.country`: ISO 3166-1 countries with their calling code, address
/// layout and the name of their tax identification number.
#[model(
    name = "res.country",
    description = "Country",
    order = "name",
    unique = "code"
)]
pub struct Country {
    pub id: i64,
    #[field(string = "Country Name", help = "Country name", required, translate)]
    pub name: String,
    #[field(string = "Country Code", help = "ISO 3166 two letter code", required)]
    pub code: String,
    #[field(help = "Main currency of the country")]
    pub currency_id: Many2one<Currency>,
    #[field(
        string = "Country Calling Code",
        help = "International dialing prefix, e.g. 1 for the United States"
    )]
    pub phone_code: Option<i64>,
    #[field(string = "Flag", help = "Emoji flag of the country")]
    pub flag: Option<String>,
    #[field(
        string = "Layout in Reports",
        help = "Display format to use for addresses belonging to this country, \
                with %(street)s, %(street2)s, %(city)s, %(state_name)s, \
                %(state_code)s, %(zip)s, %(country_name)s and %(country_code)s",
        text
    )]
    pub address_format: Option<String>,
    #[field(
        string = "Customer Name Position",
        help = "Whether the name goes before or after the address",
        selection = [("before", "Before Address"), ("after", "After Address")],
        default = "before"
    )]
    pub name_position: String,
    #[field(
        string = "Vat Label",
        help = "Name of the tax identification number in this country",
        translate
    )]
    pub vat_label: Option<String>,
    #[field(
        string = "Zip Required",
        help = "Addresses of this country need a zip code",
        default = false
    )]
    pub zip_required: bool,
    #[field(
        string = "State Required",
        help = "Addresses of this country need a state",
        default = false
    )]
    pub state_required: bool,
    #[field(
        string = "States",
        help = "Subdivisions of the country",
        inverse = "country_id"
    )]
    pub state_ids: One2many<CountryState>,
    #[field(
        string = "Country Groups",
        help = "Groups the country belongs to",
        relation = "res_country_res_country_group_rel",
        column = "res_country_id",
        comodel_column = "res_country_group_id"
    )]
    pub country_group_ids: Many2many<CountryGroup>,
}
