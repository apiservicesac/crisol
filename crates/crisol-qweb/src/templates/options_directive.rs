/// `t-options` (a dict) and its `t-options-key` entries.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OptionsDirective {
    pub base: Option<Expression>,
    pub entries: Vec<(String, Expression)>,
}

impl OptionsDirective {
    pub fn is_empty(&self) -> bool {
        self.base.is_none() && self.entries.is_empty()
    }
}
use crisol_expression::Expression;
