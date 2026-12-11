use crate::{DynamicValue, FormatString};
use crisol_expression::Expression;

#[derive(Debug, Clone, PartialEq)]
pub struct CallDirective {
    pub template: FormatString,
    pub arguments: Vec<(String, DynamicValue)>,
    pub spread: Option<Expression>,
    pub language: Option<Expression>,
}
