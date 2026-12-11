use crisol_core::{
    CrisolError, Domain, DomainOperator, FieldComputer, FieldSearch, FieldValues, Value,
};

use crate::services::PhoneSearch;

pub struct PhoneMobileSearch;

impl PhoneMobileSearch {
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
