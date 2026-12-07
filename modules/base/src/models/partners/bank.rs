use crisol_core::typed::Many2one;
use crisol_macros::model;

use crate::models::{Country, CountryState};

/// `res.bank`: a financial institution where contacts hold accounts.
#[model(name = "res.bank", description = "Bank", order = "name, id")]
pub struct Bank {
    pub id: i64,
    #[field(string = "Name", help = "Name of the bank", required)]
    pub name: String,
    #[field(string = "Street", help = "Street of the bank's address")]
    pub street: Option<String>,
    #[field(string = "Street2", help = "Second line of the bank's address")]
    pub street2: Option<String>,
    #[field(string = "Zip", help = "Postal code of the bank's address")]
    pub zip: Option<String>,
    #[field(string = "City", help = "City of the bank's address")]
    pub city: Option<String>,
    #[field(string = "Fed. State", help = "State of the bank's address")]
    pub state: Many2one<CountryState>,
    #[field(string = "Country", help = "Country of the bank's address")]
    pub country: Many2one<Country>,
    #[field(string = "Email", help = "Email address of the bank")]
    pub email: Option<String>,
    #[field(string = "Phone", help = "Phone number of the bank")]
    pub phone: Option<String>,
    #[field(string = "Active", help = "Archived banks are hidden", default = true)]
    pub active: bool,
    #[field(
        string = "Bank Identifier Code",
        help = "Sometimes called BIC or Swift.",
        index
    )]
    pub bic: Option<String>,
}
