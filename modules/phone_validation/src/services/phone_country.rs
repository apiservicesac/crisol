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
