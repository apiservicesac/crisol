use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};

/// `complete_name`, the display name of contacts: `Company, Person` for a
/// person of a company, and the address type (`Acme, Invoice`) for an
/// address without a name, as Odoo's `_get_complete_name`.
pub struct PartnerCompleteName;

impl PartnerCompleteName {
    /// Address types shown in place of a missing name.
    pub const DISPLAYED_TYPES: [(&'static str, &'static str); 3] = [
        ("invoice", "Invoice"),
        ("delivery", "Delivery"),
        ("other", "Other"),
    ];
}

impl FieldComputer for PartnerCompleteName {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let text = |field: &str| {
            record
                .get(field)
                .and_then(Value::as_text)
                .filter(|text| !text.is_empty())
        };
        let mut name = text("name").unwrap_or_default().to_owned();
        let has_parent = record
            .get("parent_id")
            .and_then(Value::as_integer)
            .is_some();
        if text("company_name").is_some() || has_parent {
            if name.is_empty() {
                let address_type = text("type").unwrap_or_default();
                if let Some((_, label)) = Self::DISPLAYED_TYPES
                    .iter()
                    .find(|(value, _)| *value == address_type)
                {
                    name = (*label).to_owned();
                }
            }
            let is_company = matches!(record.get("is_company"), Some(Value::Boolean(true)));
            if !is_company {
                let company = text("commercial_company_name")
                    .or_else(|| text("parent_name"))
                    .unwrap_or_default();
                name = format!("{company}, {name}");
            }
        }
        let name = name.trim();
        Ok(if name.is_empty() {
            Value::Null
        } else {
            Value::from(name)
        })
    }
}
