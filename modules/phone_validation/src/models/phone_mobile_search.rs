use crisol_core::{
    CrisolError, Domain, DomainOperator, FieldComputer, FieldSearch, FieldValues, Value,
};

use crate::services::PhoneSearch;

/// `phone_mobile_search`: a field without value that searches the phone
/// numbers of a record however they were typed (Odoo's
/// `mail.thread.phone.phone_mobile_search`).
pub struct PhoneMobileSearch;

impl PhoneMobileSearch {
    /// The number fields searched besides the sanitized number (Odoo's
    /// `_phone_get_number_fields`: Odoo 19 contacts have only `phone`).
    pub const NUMBER_FIELDS: [&'static str; 1] = ["phone"];
}

impl FieldComputer for PhoneMobileSearch {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let _ = record;
        Ok(Value::Null)
    }
}

impl FieldSearch for PhoneMobileSearch {
    fn search(
        &self,
        operator: DomainOperator,
        value: &serde_json::Value,
    ) -> Result<Domain, CrisolError> {
        PhoneSearch::domain(&Self::NUMBER_FIELDS, operator, value)
    }
}
