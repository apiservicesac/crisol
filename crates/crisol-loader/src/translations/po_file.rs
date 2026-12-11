use std::collections::{HashMap, HashSet};

use crate::PoEntry;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PoFile {
    pub header_comments: Vec<String>,
    pub metadata: Vec<(String, String)>,
    pub entries: Vec<PoEntry>,
}

impl PoFile {
    pub fn merge_template(&mut self, template: &Self) {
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
