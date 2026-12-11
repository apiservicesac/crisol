use std::collections::BTreeMap;

use super::Value;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FieldValues {
    values: BTreeMap<String, Value>,
}

impl FieldValues {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with(mut self, field_name: &str, value: impl Into<Value>) -> Self {
        self.values.insert(field_name.to_owned(), value.into());
        self
    }

    pub fn insert(&mut self, field_name: &str, value: Value) {
        self.values.insert(field_name.to_owned(), value);
    }

    pub fn get(&self, field_name: &str) -> Option<&Value> {
        self.values.get(field_name)
    }

    pub fn remove(&mut self, field_name: &str) -> Option<Value> {
        self.values.remove(field_name)
    }

    pub fn contains(&self, field_name: &str) -> bool {
        self.values.contains_key(field_name)
    }

    pub fn field_names(&self) -> impl Iterator<Item = &str> {
        self.values.keys().map(String::as_str)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &Value)> {
        self.values
            .iter()
            .map(|(name, value)| (name.as_str(), value))
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    pub fn to_json(&self) -> serde_json::Value {
        serde_json::Value::Object(
            self.values
                .iter()
                .map(|(name, value)| (name.clone(), value.to_json()))
                .collect(),
        )
    }
}
