use std::collections::HashSet;

use crate::ExternalIdentifier;

/// The external identifiers the data files of an installation loaded (Odoo's
/// `loaded_xmlids`), `noupdate` records left as they are included: the ones
/// of the updated modules that are not here are orphans (`OrphanCleaner`).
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
