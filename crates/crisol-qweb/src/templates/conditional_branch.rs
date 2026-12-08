use crate::TemplateElement;
use crisol_expression::Expression;

/// One element of a `t-if`/`t-elif`/`t-else` chain; `t-else` has no condition.
#[derive(Debug, Clone, PartialEq)]
pub struct ConditionalBranch {
    pub condition: Option<Expression>,
    pub element: TemplateElement,
}
