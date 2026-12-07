use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};

/// `commercial_partner_id`: the company a contact belongs to, the contact
/// itself when it is a company or has no parent, as Odoo's
/// `_compute_commercial_partner`. The parent's commercial partner is read from
/// the stored related `parent_commercial_partner_id`, so a change climbs down
/// the whole hierarchy.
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
