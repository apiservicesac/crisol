use crate::TemplateElement;
use crisol_expression::Expression;

#[derive(Debug, Clone, PartialEq)]
pub struct ConditionalBranch {
    pub condition: Option<Expression>,
    pub element: TemplateElement,
}
