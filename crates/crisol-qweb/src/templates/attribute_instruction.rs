use crate::DynamicValue;
use crisol_expression::Expression;

/// How an attribute of an element is produced.
#[derive(Debug, Clone, PartialEq)]
pub enum AttributeInstruction {
    Static {
        name: String,
        value: String,
    },
    /// `t-att-name` or `t-attf-name`.
    Dynamic {
        name: String,
        value: DynamicValue,
    },
    /// `t-att`: a dict, or a `(name, value)` pair, of attributes.
    Spread(Expression),
}
