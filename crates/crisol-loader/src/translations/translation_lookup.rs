use std::collections::HashMap;

use crate::{PoFile, PoReference};

/// The translations of a module's `.po` file, found by reference and
/// source first (an entry with its own `msgctxt` translates only its
/// references; a view or a code file has many sources), then by source.
#[derive(Debug, Clone, Default)]
pub(crate) struct TranslationLookup {
    by_reference: HashMap<(PoReference, String), String>,
    by_source: HashMap<String, String>,
}

impl TranslationLookup {
    /// Adds a file; later files override earlier ones.
    pub(crate) fn add(&mut self, file: &PoFile) {
        for entry in file.entries.iter().filter(|entry| entry.is_translated()) {
            for reference in &entry.references {
                self.by_reference.insert(
                    (reference.clone(), entry.source.clone()),
                    entry.translation.clone(),
                );
            }
            if entry.context.is_none() {
                self.by_source
                    .insert(entry.source.clone(), entry.translation.clone());
            }
        }
    }

    pub(crate) fn of_reference(&self, reference: &PoReference, source: &str) -> Option<&str> {
        self.by_reference
            .get(&(reference.clone(), source.to_owned()))
            .map(String::as_str)
    }

    pub(crate) fn of_source(&self, source: &str) -> Option<&str> {
        self.by_source.get(source).map(String::as_str)
    }
}
