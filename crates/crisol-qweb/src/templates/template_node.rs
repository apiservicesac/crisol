use crate::{ConditionalBranch, TemplateElement};

#[derive(Debug, Clone, PartialEq)]
pub enum TemplateNode {
    Static(String),
    Element(Box<TemplateElement>),
    Conditional(Vec<ConditionalBranch>),
}
