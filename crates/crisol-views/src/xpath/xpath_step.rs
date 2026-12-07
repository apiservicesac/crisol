use super::xpath_axis::XPathAxis;
use super::xpath_predicate::XPathPredicate;
use crate::XmlElement;

/// One location step: axis, node test (`None` is `*`) and predicates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct XPathStep {
    pub(crate) axis: XPathAxis,
    pub(crate) tag_name: Option<String>,
    pub(crate) predicates: Vec<XPathPredicate>,
}

impl XPathStep {
    /// Applies the step from each context path; predicates such as `[1]` count
    /// candidates per parent, as XPath does.
    pub(crate) fn apply(&self, root: &XmlElement, contexts: &[Vec<usize>]) -> Vec<Vec<usize>> {
        let groups = contexts
            .iter()
            .flat_map(|context| match self.axis {
                XPathAxis::SelfNode => vec![vec![context.clone()]],
                XPathAxis::Child => vec![Self::child_paths(root, context)],
                XPathAxis::Descendant => Self::descendant_or_self_paths(root, context)
                    .iter()
                    .map(|path| Self::child_paths(root, path))
                    .collect(),
            })
            .collect();
        self.select(root, groups)
    }

    /// Applies the step from the document node, whose only child is `root`.
    pub(crate) fn apply_from_document(&self, root: &XmlElement) -> Vec<Vec<usize>> {
        let mut groups = vec![vec![Vec::new()]];
        if self.axis == XPathAxis::Descendant {
            groups.extend(
                root.element_paths()
                    .iter()
                    .map(|path| Self::child_paths(root, path)),
            );
        }
        self.select(root, groups)
    }

    fn select(&self, root: &XmlElement, groups: Vec<Vec<Vec<usize>>>) -> Vec<Vec<usize>> {
        let mut selected: Vec<Vec<usize>> = groups
            .into_iter()
            .flat_map(|group| {
                let candidates = group
                    .into_iter()
                    .filter(|path| {
                        root.element_at(path)
                            .is_some_and(|element| self.matches_tag(element))
                    })
                    .collect();
                self.predicates
                    .iter()
                    .fold(candidates, |candidates, predicate| {
                        predicate.filter(root, candidates)
                    })
            })
            .collect();
        selected.sort();
        selected.dedup();
        selected
    }

    fn matches_tag(&self, element: &XmlElement) -> bool {
        self.tag_name
            .as_deref()
            .is_none_or(|tag_name| element.name == tag_name)
    }

    fn child_paths(root: &XmlElement, parent: &[usize]) -> Vec<Vec<usize>> {
        root.element_at(parent)
            .map(|element| {
                element
                    .children
                    .iter()
                    .enumerate()
                    .filter(|(_, child)| child.as_element().is_some())
                    .map(|(index, _)| [parent, &[index]].concat())
                    .collect()
            })
            .unwrap_or_default()
    }

    fn descendant_or_self_paths(root: &XmlElement, context: &[usize]) -> Vec<Vec<usize>> {
        root.element_at(context)
            .map(|element| {
                element
                    .element_paths()
                    .iter()
                    .map(|path| [context, path].concat())
                    .collect()
            })
            .unwrap_or_default()
    }
}
