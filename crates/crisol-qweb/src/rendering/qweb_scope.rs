use std::collections::HashMap;

use crate::QwebValue;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct QwebScope {
    values: HashMap<String, QwebValue>,
}

impl QwebScope {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with(mut self, name: &str, value: QwebValue) -> Self {
        self.set(name, value);
        self
    }

    pub fn get(&self, name: &str) -> Option<&QwebValue> {
        self.values.get(name)
    }

    pub fn set(&mut self, name: &str, value: QwebValue) {
        self.values.insert(name.to_owned(), value);
    }
}
