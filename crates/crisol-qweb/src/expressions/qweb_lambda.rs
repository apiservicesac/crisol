use crisol_expression::Expression;
use std::sync::Arc;

use crate::QwebScope;

/// A `lambda` with the variables it was created among.
#[derive(Debug, Clone, PartialEq)]
pub struct QwebLambda {
    pub parameters: Vec<String>,
    pub body: Arc<Expression>,
    pub scope: QwebScope,
}
