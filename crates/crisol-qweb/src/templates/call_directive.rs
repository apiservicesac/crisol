use crate::{DynamicValue, Expression, FormatString};

/// `t-call`: the template's name (a format string), the variables given
/// as attributes and `t-args`, and the language of `t-lang`.
#[derive(Debug, Clone, PartialEq)]
pub struct CallDirective {
    pub template: FormatString,
    pub arguments: Vec<(String, DynamicValue)>,
    pub spread: Option<Expression>,
    pub language: Option<Expression>,
}
