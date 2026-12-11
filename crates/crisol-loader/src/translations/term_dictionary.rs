use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct TermDictionary {
    terms: BTreeMap<String, BTreeMap<String, String>>,
}

impl TermDictionary {
    pub(crate) fn insert(&mut self, term: &str, language: &str, translation: &str) {
        self.terms
            .entry(term.to_owned())
            .or_default()
            .insert(language.to_owned(), translation.to_owned());
    }

    pub(crate) fn get(&self, term: &str, language: &str) -> Option<&str> {
        self.terms.get(term)?.get(language).map(String::as_str)
    }

    pub(crate) fn languages(&self) -> BTreeSet<String> {
        self.terms
            .values()
            .flat_map(BTreeMap::keys)
            .cloned()
            .collect()
    }

    pub(crate) fn entries(&self) -> impl Iterator<Item = (&str, &str, &str)> {
        self.terms.iter().flat_map(|(term, translations)| {
            translations.iter().map(move |(language, translation)| {
                (term.as_str(), language.as_str(), translation.as_str())
            })
        })
    }
}
