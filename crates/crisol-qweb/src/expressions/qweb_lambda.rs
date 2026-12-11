use crisol_expression::Expression;
use std::sync::Arc;

use crate::QwebScope;

#[derive(Debug, Clone, PartialEq)]
pub struct QwebLambda {
    pub parameters: Vec<String>,
    pub body: Arc<Expression>,
    pub scope: QwebScope,
}
