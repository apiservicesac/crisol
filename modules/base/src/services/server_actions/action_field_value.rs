use crisol_core::{FieldKind, Value};
use crisol_orm::OrmError;
use serde_json::Value as Json;

pub(crate) struct ActionFieldValue;

impl ActionFieldValue {
    pub(crate) fn parse(kind: &FieldKind, text: &str) -> Result<Value, OrmError> {
        let text = text.trim();
        let json = match kind {
            FieldKind::Char
            | FieldKind::Text
            | FieldKind::Html
            | FieldKind::Selection(_)
            | FieldKind::Date
            | FieldKind::DateTime => Json::String(text.to_owned()),
            _ if text.is_empty() => Json::Null,
            _ => serde_json::from_str(text).unwrap_or_else(|_| Json::String(text.to_owned())),
        };
        Ok(Value::from_json(kind, &json)?)
    }
}
