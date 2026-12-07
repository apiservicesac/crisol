use crisol_core::{CrisolError, FieldComputer, FieldInverse, FieldValues, Value};

/// `company_type`, the Person / Company choice of the contact form: computed
/// from `is_company` and written back to it (Odoo's `_compute_company_type`
/// and `_write_company_type`). Only an interface field: business logic reads
/// `is_company`.
pub struct CompanyType;

impl CompanyType {
    pub const FIELD: &'static str = "company_type";
    pub const PERSON: &'static str = "person";
    pub const COMPANY: &'static str = "company";
}

impl FieldComputer for CompanyType {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let is_company = matches!(record.get("is_company"), Some(Value::Boolean(true)));
        Ok(Value::from(if is_company {
            Self::COMPANY
        } else {
            Self::PERSON
        }))
    }
}

impl FieldInverse for CompanyType {
    fn inverse(&self, values: &FieldValues) -> Result<FieldValues, CrisolError> {
        let is_company = values.get(Self::FIELD).and_then(Value::as_text) == Some(Self::COMPANY);
        Ok(FieldValues::new().with("is_company", is_company))
    }
}
