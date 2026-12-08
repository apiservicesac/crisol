use crisol_expression::{
    ComparisonOperator, Expression, ExpressionLiteral, ExpressionParser, UnaryOperator,
};

use crate::{ViewError, ViewExpression, ViewLiteral};

/// Reads the safe Python subset of Odoo 17 view attributes: field names
/// (dotted for `parent.state`), literals, lists and tuples of literals,
/// dicts with text keys, `not`/`and`/`or` and one comparison. The text is
/// parsed by `crisol-expression`; calls, subscripts, arithmetic and the
/// rest of Python are refused here, so the web client never meets them.
pub struct ViewExpressionParser<'expression> {
    expression: &'expression str,
}

impl<'expression> ViewExpressionParser<'expression> {
    pub fn parse(expression: &'expression str) -> Result<ViewExpression, ViewError> {
        let parsed =
            ExpressionParser::parse(expression).map_err(|error| ViewError::InvalidExpression {
                expression: expression.to_owned(),
                reason: error.to_string(),
            })?;
        Self { expression }.view_expression(&parsed)
    }

    fn view_expression(&self, expression: &Expression) -> Result<ViewExpression, ViewError> {
        Ok(match expression {
            Expression::Name(_) | Expression::Attribute { .. } => {
                ViewExpression::Field(expression.dotted_name().ok_or_else(|| {
                    self.invalid("attribute access is only allowed on field names")
                })?)
            }
            Expression::Literal(_)
            | Expression::Unary {
                operator: UnaryOperator::Negate,
                ..
            } => ViewExpression::Literal(self.literal(expression)?),
            Expression::List(items) | Expression::Tuple(items) => ViewExpression::List(
                items
                    .iter()
                    .map(|item| self.literal(item))
                    .collect::<Result<_, _>>()?,
            ),
            Expression::Dict(entries) => ViewExpression::Dict(
                entries
                    .iter()
                    .map(|(key, value)| match key {
                        Expression::Literal(ExpressionLiteral::Text(key)) => {
                            Ok((key.clone(), self.view_expression(value)?))
                        }
                        _ => Err(self.invalid("dict keys must be texts")),
                    })
                    .collect::<Result<_, _>>()?,
            ),
            Expression::Unary {
                operator: UnaryOperator::Not,
                operand,
            } => ViewExpression::Not(Box::new(self.view_expression(operand)?)),
            Expression::And(left, right) => ViewExpression::And(
                Box::new(self.view_expression(left)?),
                Box::new(self.view_expression(right)?),
            ),
            Expression::Or(left, right) => ViewExpression::Or(
                Box::new(self.view_expression(left)?),
                Box::new(self.view_expression(right)?),
            ),
            Expression::Comparison { first, rest } => self.comparison(first, rest)?,
            Expression::Call { .. } => return Err(self.invalid("function calls are not supported")),
            Expression::Subscript { .. } | Expression::Slice { .. } => {
                return Err(self.invalid("subscripts are not supported"));
            }
            Expression::Unary { .. } | Expression::Binary { .. } => {
                return Err(self.invalid("arithmetic operators are not supported"));
            }
            Expression::Conditional { .. } | Expression::Lambda { .. } => {
                return Err(self.invalid("conditional expressions and lambdas are not supported"));
            }
        })
    }

    fn comparison(
        &self,
        first: &Expression,
        rest: &[(ComparisonOperator, Expression)],
    ) -> Result<ViewExpression, ViewError> {
        let [(operator, right)] = rest else {
            return Err(self.invalid("chained comparisons are not supported"));
        };
        if matches!(operator, ComparisonOperator::Is | ComparisonOperator::IsNot) {
            return Err(self.invalid("`is` comparisons are not supported"));
        }
        Ok(ViewExpression::Comparison {
            operator: *operator,
            left: Box::new(self.view_expression(first)?),
            right: Box::new(self.view_expression(right)?),
        })
    }

    /// A literal, or a number with a minus sign.
    fn literal(&self, expression: &Expression) -> Result<ViewLiteral, ViewError> {
        match expression {
            Expression::Literal(literal) => Ok(ViewLiteral::from(literal)),
            Expression::Unary {
                operator: UnaryOperator::Negate,
                operand,
            } => match operand.as_ref() {
                Expression::Literal(ExpressionLiteral::Integer(integer)) => {
                    Ok(ViewLiteral::Integer(-integer))
                }
                Expression::Literal(ExpressionLiteral::Float(float)) => {
                    Ok(ViewLiteral::Float(-float))
                }
                _ => Err(self.invalid("`-` is only allowed before a number")),
            },
            _ => Err(self.invalid("list and tuple items must be literals")),
        }
    }

    fn invalid(&self, reason: &str) -> ViewError {
        ViewError::InvalidExpression {
            expression: self.expression.to_owned(),
            reason: reason.to_owned(),
        }
    }
}
