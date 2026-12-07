use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};

/// `commercial_company_name`: the name of the company a contact belongs to,
/// else the free `company_name` it was given (Odoo's
/// `_compute_commercial_company_name`).
pub struct CommercialCompanyName;

impl FieldComputer for CommercialCompanyName {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let text = |field: &str| {
            record
                .get(field)
                .and_then(Value::as_text)
                .filter(|text| !text.is_empty())
        };
        let is_company = matches!(record.get("is_company"), Some(Value::Boolean(true)));
        let has_parent = record
            .get("parent_id")
            .and_then(Value::as_integer)
            .is_some();
        let name = if is_company {
            text("name")
        } else if has_parent {
            text("parent_commercial_company_name").or_else(|| text("company_name"))
        } else {
            text("company_name")
        };
        Ok(name.map_or(Value::Null, Value::from))
    }
}
