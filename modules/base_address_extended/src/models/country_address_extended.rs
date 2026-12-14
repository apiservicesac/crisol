use crisol_macros::extend;
use crisol_module_base::models::Country;

#[extend(model = Country::NAME)]
pub struct CountryAddressExtended {
    #[field(
        string = "Enforce Cities",
        help = "Check this box to ensure every address created in that country has a 'City' chosen in the list of the country's cities."
    )]
    pub enforce_cities: bool,
    #[field(
        string = "Street Format",
        help = "Format to use for streets belonging to this country.\n\nYou can use the python-style string pattern with all the fields of the street (for example, use '%(street_name)s, %(street_number)s' if you want to display the street name, followed by a comma and the house number)\n%(street_name)s: the name of the street\n%(street_number)s: the house number\n%(street_number2)s: the door number"
    )]
    pub street_format: Option<String>,
}
