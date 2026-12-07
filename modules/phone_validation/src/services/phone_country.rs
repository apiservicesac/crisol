/// The country a phone number is read for: its ISO code (`PE`) and its
/// calling code (51), Odoo's `country.code` and `country.phone_code`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PhoneCountry {
    pub code: String,
    pub phone_code: Option<u16>,
}

impl PhoneCountry {
    pub fn new(code: &str, phone_code: Option<u16>) -> Self {
        Self {
            code: code.to_uppercase(),
            phone_code,
        }
    }
}
