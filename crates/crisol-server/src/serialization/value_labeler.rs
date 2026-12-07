use std::collections::HashMap;

use crisol_core::CodeTerm;
use crisol_core::{FieldDefinition, FieldKind, Value};
use crisol_loader::TranslationCatalog;

use super::FieldLabels;

/// Human text for a field value: option labels, record names, Yes/No, "File"
/// for contents, or "None" for empty values, in the user's language.
pub(crate) struct ValueLabeler<'a> {
    pub translations: &'a TranslationCatalog,
    pub language: &'a str,
    pub labels: &'a FieldLabels,
    /// Display names of the many2one values involved, by id.
    pub names: &'a HashMap<i64, String>,
}

impl ValueLabeler<'_> {
    pub(crate) const EMPTY: CodeTerm = CodeTerm::new("base", "None", file!());
    pub(crate) const YES: CodeTerm = CodeTerm::new("base", "Yes", file!());
    pub(crate) const NO: CodeTerm = CodeTerm::new("base", "No", file!());
    /// A binary or image value: its checksum means nothing to a reader.
    pub(crate) const FILE: CodeTerm = CodeTerm::new("base", "File", file!());

    pub(crate) fn label(&self, field: &FieldDefinition, value: &Value) -> String {
        match (&field.kind, value) {
            (_, Value::Null) => self.message(&Self::EMPTY),
            (FieldKind::Boolean, Value::Boolean(flag)) => {
                self.message(if *flag { &Self::YES } else { &Self::NO })
            }
            (FieldKind::Selection(options), Value::Text(text)) => options
                .iter()
                .find(|option| &option.value == text)
                .map_or_else(
                    || text.clone(),
                    |option| {
                        self.labels
                            .option(field, &option.value, &option.label)
                            .to_owned()
                    },
                ),
            (kind, Value::Text(_)) if kind.is_binary() => self.message(&Self::FILE),
            (FieldKind::Many2one { .. }, Value::Integer(id)) => self
                .names
                .get(id)
                .cloned()
                .unwrap_or_else(|| format!("#{id}")),
            (_, Value::Text(text)) => text.clone(),
            (_, Value::Decimal(number)) => number.normalize().to_string(),
            (_, other) => match other.to_json() {
                serde_json::Value::String(text) => text,
                json => json.to_string(),
            },
        }
    }

    fn message(&self, term: &CodeTerm) -> String {
        self.translations.code_message(term, self.language)
    }
}
