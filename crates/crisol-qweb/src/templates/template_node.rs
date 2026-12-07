use crate::{ConditionalBranch, TemplateElement};

/// A compiled piece of a template.
#[derive(Debug, Clone, PartialEq)]
pub enum TemplateNode {
    /// HTML written as it is: text and elements without directives.
    Static(String),
    Element(Box<TemplateElement>),
    /// A `t-if` with the `t-elif` and `t-else` siblings that follow it.
    Conditional(Vec<ConditionalBranch>),
}
