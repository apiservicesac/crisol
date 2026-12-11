#[derive(Debug, Clone, PartialEq)]
pub enum OutputDirective {
    Out(Expression),
    Field {
        record: Expression,
        field_name: String,
    },
}
use crisol_expression::Expression;
