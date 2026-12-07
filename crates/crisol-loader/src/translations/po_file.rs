use std::collections::{HashMap, HashSet};

use crate::PoEntry;

/// A parsed `.po` or `.pot` file: the header comments and metadata, then the entries.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PoFile {
    /// `# ...` lines before the header entry, without the `# ` prefix.
    pub header_comments: Vec<String>,
    /// `Key: value` lines of the header entry, in order.
    pub metadata: Vec<(String, String)>,
    pub entries: Vec<PoEntry>,
}

impl PoFile {
    pub fn metadata_value(&self, key: &str) -> Option<&str> {
        self.metadata
            .iter()
            .find(|(existing, _)| existing == key)
            .map(|(_, value)| value.as_str())
    }

    /// Takes modules, comments and references from the module's template,
    /// like Odoo (the `.pot` is regenerated from the code, `.po` comments
    /// get outdated): an entry with the same context and source takes them,
    /// an entry whose source the template no longer has is obsolete and
    /// dropped, and an entry with its own context keeps its references.
    pub fn merge_template(&mut self, template: &PoFile) {
        let current: HashMap<(Option<String>, String), &PoEntry> = template
            .entries
            .iter()
            .map(|entry| ((entry.context.clone(), entry.source.clone()), entry))
            .collect();
        let sources: HashSet<&str> = template
            .entries
            .iter()
            .map(|entry| entry.source.as_str())
            .collect();
        self.entries.retain_mut(|entry| {
            if !sources.contains(entry.source.as_str()) {
                return false;
            }
            let key = (entry.context.clone(), entry.source.clone());
            if let Some(reference) = current.get(&key) {
                entry.modules = reference.modules.clone();
                entry.comments = reference.comments.clone();
                entry.references = reference.references.clone();
                entry.flags = reference.flags.clone();
            }
            true
        });
    }
}
