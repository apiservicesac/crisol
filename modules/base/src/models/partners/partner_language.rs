use crisol_core::{CrisolError, FieldComputer, FieldValues, Value};

/// `lang` of a contact: its company's language when it belongs to one that
/// has a language, else its own, which defaults to the language of the user
/// who creates it (Odoo's `_compute_lang`, stored and writable).
pub struct PartnerLanguage;

impl PartnerLanguage {
    pub const PARENT_LANGUAGE: &'static str = "parent_id.lang";
}

impl FieldComputer for PartnerLanguage {
    fn compute(&self, record: &FieldValues) -> Result<Value, CrisolError> {
        let has_parent = record
            .get("parent_id")
            .and_then(Value::as_integer)
            .is_some();
        let parent_language = record
            .get(Self::PARENT_LANGUAGE)
            .filter(|language| !language.is_null());
        Ok(match (has_parent, parent_language) {
            (true, Some(language)) => language.clone(),
            _ => record.get("lang").cloned().unwrap_or(Value::Null),
        })
    }
}
