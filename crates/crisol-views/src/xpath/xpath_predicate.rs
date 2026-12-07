use super::xpath_condition::XPathCondition;
use crate::XmlElement;

/// One `[...]` filter of an XPath step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum XPathPredicate {
    /// `[n]`, 1-based.
    Position(usize),
    /// Conditions joined by `and`.
    Conditions(Vec<XPathCondition>),
}

impl XPathPredicate {
    pub(crate) fn filter(&self, root: &XmlElement, candidates: Vec<Vec<usize>>) -> Vec<Vec<usize>> {
        match self {
            Self::Position(position) => candidates
                .into_iter()
                .nth(position - 1)
                .into_iter()
                .collect(),
            Self::Conditions(conditions) => candidates
                .into_iter()
                .filter(|path| {
                    root.element_at(path).is_some_and(|element| {
                        conditions
                            .iter()
                            .all(|condition| condition.matches(element))
                    })
                })
                .collect(),
        }
    }
}
