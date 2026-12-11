use super::xpath_parser::XPathParser;
use super::xpath_step::XPathStep;
use crate::{ViewError, XmlElement};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XPathExpression {
    absolute: bool,
    steps: Vec<XPathStep>,
}

impl XPathExpression {
    pub fn parse(source: &str) -> Result<Self, ViewError> {
        XPathParser::new(source).parse()
    }

    pub(crate) fn new(absolute: bool, steps: Vec<XPathStep>) -> Self {
        Self { absolute, steps }
    }

    pub fn evaluate(&self, root: &XmlElement) -> Vec<Vec<usize>> {
        let Some((first, rest)) = self.steps.split_first() else {
            return Vec::new();
        };
        let initial = match self.absolute {
            true => first.apply_from_document(root),
            false => first.apply(root, &[Vec::new()]),
        };
        rest.iter()
            .fold(initial, |contexts, step| step.apply(root, &contexts))
    }

    pub fn evaluate_first(&self, root: &XmlElement) -> Option<Vec<usize>> {
        self.evaluate(root).into_iter().next()
    }
}
