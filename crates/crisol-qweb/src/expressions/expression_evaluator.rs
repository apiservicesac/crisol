use crisol_expression::{Expression, UnaryOperator};
use std::sync::Arc;

use crisol_core::BoxFuture;

use crate::{
    BuiltinFunction, QwebContext, QwebError, QwebLambda, QwebRecords, QwebScope, QwebValue,
    RecordsMethods, ValueArithmetic, ValueComparison, ValueIterator, ValueMethods,
};

/// Evaluates expressions against a scope, reaching records through the
/// `QwebContext`.
pub struct ExpressionEvaluator;

impl ExpressionEvaluator {
    pub fn evaluate<'a>(
        expression: &'a Expression,
        scope: &'a QwebScope,
        context: &'a mut dyn QwebContext,
    ) -> BoxFuture<'a, Result<QwebValue, QwebError>> {
        Box::pin(async move {
            match expression {
                Expression::Literal(literal) => Ok(QwebValue::from(literal)),
                Expression::Name(name) => Ok(scope.get(name).cloned().unwrap_or(QwebValue::None)),
                Expression::List(items) | Expression::Tuple(items) => Ok(QwebValue::list(
                    Self::evaluate_all(items, scope, context).await?,
                )),
                Expression::Dict(entries) => {
                    let mut values = Vec::with_capacity(entries.len());
                    for (key, value) in entries {
                        let key = Self::evaluate(key, scope, &mut *context).await?;
                        let value = Self::evaluate(value, scope, &mut *context).await?;
                        values.push((key, value));
                    }
                    Ok(QwebValue::dict(values))
                }
                Expression::Attribute { object, name } => {
                    let object = Self::evaluate(object, scope, &mut *context).await?;
                    Self::attribute(&object, name, context).await
                }
                Expression::Subscript { object, index } => {
                    let object = Self::evaluate(object, scope, &mut *context).await?;
                    let index = Self::evaluate(index, scope, &mut *context).await?;
                    Self::subscript(&object, &index)
                }
                Expression::Slice {
                    object,
                    start,
                    stop,
                } => {
                    let object = Self::evaluate(object, scope, &mut *context).await?;
                    let start = match start {
                        Some(start) => Self::evaluate(start, scope, &mut *context)
                            .await?
                            .as_integer(),
                        None => None,
                    };
                    let stop = match stop {
                        Some(stop) => Self::evaluate(stop, scope, &mut *context)
                            .await?
                            .as_integer(),
                        None => None,
                    };
                    Self::slice(&object, start, stop)
                }
                Expression::Call {
                    function,
                    arguments,
                    keywords,
                } => Self::call(function, arguments, keywords, scope, context).await,
                Expression::Unary { operator, operand } => {
                    let operand = Self::evaluate(operand, scope, context).await?;
                    Self::unary(*operator, &operand)
                }
                Expression::Binary {
                    operator,
                    left,
                    right,
                } => {
                    let left = Self::evaluate(left, scope, &mut *context).await?;
                    let right = Self::evaluate(right, scope, &mut *context).await?;
                    ValueArithmetic::apply(*operator, &left, &right)
                }
                Expression::Comparison { first, rest } => {
                    let mut left = Self::evaluate(first, scope, &mut *context).await?;
                    for (operator, right) in rest {
                        let right = Self::evaluate(right, scope, &mut *context).await?;
                        if !ValueComparison::compare(*operator, &left, &right)? {
                            return Ok(QwebValue::Boolean(false));
                        }
                        left = right;
                    }
                    Ok(QwebValue::Boolean(true))
                }
                Expression::And(left, right) => {
                    let left = Self::evaluate(left, scope, &mut *context).await?;
                    match left.is_truthy() {
                        true => Self::evaluate(right, scope, context).await,
                        false => Ok(left),
                    }
                }
                Expression::Or(left, right) => {
                    let left = Self::evaluate(left, scope, &mut *context).await?;
                    match left.is_truthy() {
                        true => Ok(left),
                        false => Self::evaluate(right, scope, context).await,
                    }
                }
                Expression::Conditional {
                    condition,
                    then,
                    otherwise,
                } => {
                    let condition = Self::evaluate(condition, scope, &mut *context).await?;
                    match condition.is_truthy() {
                        true => Self::evaluate(then, scope, context).await,
                        false => Self::evaluate(otherwise, scope, context).await,
                    }
                }
                Expression::Lambda { parameters, body } => {
                    Ok(QwebValue::Lambda(Arc::new(QwebLambda {
                        parameters: parameters.clone(),
                        body: body.clone(),
                        scope: scope.clone(),
                    })))
                }
            }
        })
    }

    /// Calls a lambda with positional arguments.
    pub(crate) fn call_lambda<'a>(
        lambda: &'a QwebLambda,
        arguments: Vec<QwebValue>,
        context: &'a mut dyn QwebContext,
    ) -> BoxFuture<'a, Result<QwebValue, QwebError>> {
        Box::pin(async move {
            if arguments.len() != lambda.parameters.len() {
                return Err(QwebError::evaluation(format!(
                    "<lambda>() takes {} arguments ({} given)",
                    lambda.parameters.len(),
                    arguments.len()
                )));
            }
            let mut scope = lambda.scope.clone();
            for (parameter, argument) in lambda.parameters.iter().zip(arguments) {
                scope.set(parameter, argument);
            }
            Self::evaluate(&lambda.body, &scope, context).await
        })
    }

    /// `object.name` for a value that is not called.
    pub async fn attribute(
        object: &QwebValue,
        name: &str,
        context: &mut dyn QwebContext,
    ) -> Result<QwebValue, QwebError> {
        match object {
            QwebValue::Records(records) => Self::record_attribute(records, name, context).await,
            other => Err(QwebError::evaluation(format!(
                "'{}' object has no attribute '{name}'",
                other.type_name()
            ))),
        }
    }

    async fn record_attribute(
        records: &QwebRecords,
        name: &str,
        context: &mut dyn QwebContext,
    ) -> Result<QwebValue, QwebError> {
        match name {
            "ids" => Ok(QwebValue::list(
                records
                    .ids
                    .iter()
                    .map(|id| QwebValue::Integer(*id))
                    .collect(),
            )),
            "_name" => Ok(QwebValue::from(records.model.as_ref())),
            "id" => match records.ids.as_slice() {
                [] => Ok(QwebValue::Boolean(false)),
                [id] => Ok(QwebValue::Integer(*id)),
                _ => Err(QwebError::evaluation(format!(
                    "Expected singleton: {}",
                    crate::ValueDisplay::text(&QwebValue::Records(records.clone()))
                ))),
            },
            field_name => context.attribute(records, field_name).await,
        }
    }

    async fn call(
        function: &Expression,
        arguments: &[Expression],
        keywords: &[(String, Expression)],
        scope: &QwebScope,
        context: &mut dyn QwebContext,
    ) -> Result<QwebValue, QwebError> {
        let target = match function {
            Expression::Attribute { object, name } => {
                Some((Self::evaluate(object, scope, &mut *context).await?, name))
            }
            _ => None,
        };
        let values = Self::evaluate_all(arguments, scope, &mut *context).await?;
        let mut keyword_values = Vec::with_capacity(keywords.len());
        for (name, keyword) in keywords {
            keyword_values.push((
                name.clone(),
                Self::evaluate(keyword, scope, &mut *context).await?,
            ));
        }
        if let Some((object, name)) = target {
            return match object {
                QwebValue::Records(records) => {
                    RecordsMethods::call(&records, name, values, keyword_values, context).await
                }
                other => ValueMethods::call(&other, name, &values),
            };
        }
        if let Expression::Name(name) = function {
            match scope.get(name) {
                Some(QwebValue::Lambda(lambda)) => {
                    let lambda = lambda.clone();
                    return Self::call_lambda(&lambda, values, context).await;
                }
                Some(other) => {
                    return Err(QwebError::evaluation(format!(
                        "'{}' object is not callable",
                        other.type_name()
                    )));
                }
                None if BuiltinFunction::is_builtin(name) => {
                    return BuiltinFunction::call(name, &values, &keyword_values);
                }
                None => {
                    return context
                        .function(name, values, keyword_values)
                        .await?
                        .ok_or_else(|| {
                            QwebError::evaluation(format!("name '{name}' is not defined"))
                        });
                }
            }
        }
        match Self::evaluate(function, scope, &mut *context).await? {
            QwebValue::Lambda(lambda) => Self::call_lambda(&lambda, values, context).await,
            other => Err(QwebError::evaluation(format!(
                "'{}' object is not callable",
                other.type_name()
            ))),
        }
    }

    async fn evaluate_all(
        expressions: &[Expression],
        scope: &QwebScope,
        context: &mut dyn QwebContext,
    ) -> Result<Vec<QwebValue>, QwebError> {
        let mut values = Vec::with_capacity(expressions.len());
        for expression in expressions {
            values.push(Self::evaluate(expression, scope, &mut *context).await?);
        }
        Ok(values)
    }

    fn unary(operator: UnaryOperator, operand: &QwebValue) -> Result<QwebValue, QwebError> {
        match (operator, operand) {
            (UnaryOperator::Not, value) => Ok(QwebValue::Boolean(!value.is_truthy())),
            (UnaryOperator::Negate, QwebValue::Integer(number)) => Ok(QwebValue::Integer(-number)),
            (UnaryOperator::Negate, QwebValue::Float(number)) => Ok(QwebValue::Float(-number)),
            (UnaryOperator::Negate, QwebValue::Decimal(number)) => Ok(QwebValue::Decimal(-number)),
            (
                UnaryOperator::Plus,
                value @ (QwebValue::Integer(_) | QwebValue::Float(_) | QwebValue::Decimal(_)),
            ) => Ok(value.clone()),
            (_, value) => Err(QwebError::evaluation(format!(
                "bad operand type for unary operator: '{}'",
                value.type_name()
            ))),
        }
    }

    fn subscript(object: &QwebValue, index: &QwebValue) -> Result<QwebValue, QwebError> {
        match object {
            QwebValue::Dict(entries) => entries
                .iter()
                .find(|(key, _)| ValueComparison::equal(key, index))
                .map(|(_, value)| value.clone())
                .ok_or_else(|| {
                    QwebError::evaluation(format!("KeyError: {}", crate::ValueDisplay::repr(index)))
                }),
            QwebValue::List(_)
            | QwebValue::Text(_)
            | QwebValue::Markup(_)
            | QwebValue::Records(_) => {
                let position = index
                    .as_integer()
                    .ok_or_else(|| QwebError::evaluation("indices must be integers"))?;
                let items = ValueIterator::items(object)?;
                let length = items.len() as i64;
                let position = if position < 0 {
                    position + length
                } else {
                    position
                };
                usize::try_from(position)
                    .ok()
                    .and_then(|position| items.into_iter().nth(position))
                    .ok_or_else(|| QwebError::evaluation("index out of range"))
            }
            other => Err(QwebError::evaluation(format!(
                "'{}' object is not subscriptable",
                other.type_name()
            ))),
        }
    }

    fn slice(
        object: &QwebValue,
        start: Option<i64>,
        stop: Option<i64>,
    ) -> Result<QwebValue, QwebError> {
        let items = ValueIterator::items(object)?;
        let length = items.len() as i64;
        let bound = |value: Option<i64>, default: i64| -> usize {
            let value = value.unwrap_or(default);
            let value = if value < 0 { value + length } else { value };
            usize::try_from(value.clamp(0, length)).unwrap_or_default()
        };
        let (start, stop) = (bound(start, 0), bound(stop, length));
        let selected: Vec<QwebValue> = items
            .into_iter()
            .skip(start)
            .take(stop.saturating_sub(start))
            .collect();
        Ok(match object {
            QwebValue::Text(_) => QwebValue::from(
                selected
                    .iter()
                    .filter_map(QwebValue::as_text)
                    .collect::<String>(),
            ),
            QwebValue::Records(records) => QwebValue::Records(
                records.browse(
                    selected
                        .iter()
                        .filter_map(|item| match item {
                            QwebValue::Records(single) => single.ids.first().copied(),
                            _ => None,
                        })
                        .collect(),
                ),
            ),
            _ => QwebValue::list(selected),
        })
    }
}
