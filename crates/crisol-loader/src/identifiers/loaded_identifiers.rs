use std::collections::HashSet;

use crisol_core::ExternalIdentifier;

#[derive(Debug, Default)]
pub struct LoadedIdentifiers {
    identifiers: HashSet<ExternalIdentifier>,
}

impl LoadedIdentifiers {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, identifier: ExternalIdentifier) {
        self.identifiers.insert(identifier);
    }

    pub fn contains(&self, identifier: &ExternalIdentifier) -> bool {
        self.identifiers.contains(identifier)
    }
}
