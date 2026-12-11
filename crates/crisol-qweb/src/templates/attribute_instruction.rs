use crate::DynamicValue;
use crisol_expression::Expression;

#[derive(Debug, Clone, PartialEq)]
pub enum AttributeInstruction {
    Static { name: String, value: String },
    Dynamic { name: String, value: DynamicValue },
    Spread(Expression),
}
