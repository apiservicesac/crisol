use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};

pub struct CommercialPartner;

impl FieldComputer for CommercialPartner {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let is_company = matches!(record.get("is_company"), Some(Value::Boolean(true)));
        let has_parent = record
            .get("parent_id")
            .and_then(Value::as_integer)
            .is_some();
        let own = record.get("id").cloned().unwrap_or(Value::Null);
        if is_company || !has_parent {
            return Ok(own);
        }
        Ok(record
            .get("parent_commercial_partner_id")
            .filter(|parent| !parent.is_null())
            .cloned()
            .unwrap_or(own))
    }
}
