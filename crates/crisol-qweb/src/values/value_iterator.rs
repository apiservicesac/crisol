use crate::{QwebError, QwebValue};

/// What Python gives when iterating a value: list items, dict keys, single
/// records, the characters of a string.
pub(crate) struct ValueIterator;

impl ValueIterator {
    pub(crate) fn items(value: &QwebValue) -> Result<Vec<QwebValue>, QwebError> {
        Ok(match value {
            QwebValue::List(items) => items.iter().cloned().collect(),
            QwebValue::Dict(entries) => entries.iter().map(|(key, _)| key.clone()).collect(),
            QwebValue::Records(records) => records
                .singles()
                .into_iter()
                .map(QwebValue::Records)
                .collect(),
            QwebValue::Text(text) | QwebValue::Markup(text) => text
                .chars()
                .map(|character| QwebValue::from(character.to_string()))
                .collect(),
            other => {
                return Err(QwebError::evaluation(format!(
                    "'{}' object is not iterable",
                    other.type_name()
                )));
            }
        })
    }
}
