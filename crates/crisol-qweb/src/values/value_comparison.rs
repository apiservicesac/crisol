use crisol_expression::ComparisonOperator;
use std::cmp::Ordering;

use crate::{QwebError, QwebValue, ValueArithmetic};

/// Python's comparisons of values: equality across number types, ordering
/// of numbers, strings and dates, `in` and `is`.
pub(crate) struct ValueComparison;

impl ValueComparison {
    pub(crate) fn compare(
        operator: ComparisonOperator,
        left: &QwebValue,
        right: &QwebValue,
    ) -> Result<bool, QwebError> {
        Ok(match operator {
            ComparisonOperator::Equal => Self::equal(left, right),
            ComparisonOperator::NotEqual => !Self::equal(left, right),
            ComparisonOperator::Less => Self::order(left, right)? == Ordering::Less,
            ComparisonOperator::LessOrEqual => Self::order(left, right)? != Ordering::Greater,
            ComparisonOperator::Greater => Self::order(left, right)? == Ordering::Greater,
            ComparisonOperator::GreaterOrEqual => Self::order(left, right)? != Ordering::Less,
            ComparisonOperator::In => Self::contains(right, left)?,
            ComparisonOperator::NotIn => !Self::contains(right, left)?,
            ComparisonOperator::Is => Self::identical(left, right),
            ComparisonOperator::IsNot => !Self::identical(left, right),
        })
    }

    pub(crate) fn equal(left: &QwebValue, right: &QwebValue) -> bool {
        match (left, right) {
            (
                QwebValue::Text(left) | QwebValue::Markup(left),
                QwebValue::Text(right) | QwebValue::Markup(right),
            ) => left == right,
            (QwebValue::List(left), QwebValue::List(right)) => {
                left.len() == right.len()
                    && left
                        .iter()
                        .zip(right.iter())
                        .all(|(left, right)| Self::equal(left, right))
            }
            (QwebValue::None, QwebValue::None) => true,
            (
                QwebValue::Integer(_) | QwebValue::Boolean(_),
                QwebValue::Integer(_) | QwebValue::Boolean(_),
            ) => left.as_integer() == right.as_integer(),
            (
                QwebValue::Integer(_)
                | QwebValue::Float(_)
                | QwebValue::Decimal(_)
                | QwebValue::Boolean(_),
                QwebValue::Integer(_)
                | QwebValue::Float(_)
                | QwebValue::Decimal(_)
                | QwebValue::Boolean(_),
            ) => {
                match (
                    ValueArithmetic::to_decimal(left),
                    ValueArithmetic::to_decimal(right),
                ) {
                    (Some(left), Some(right)) => left == right,
                    _ => ValueArithmetic::to_float(left) == ValueArithmetic::to_float(right),
                }
            }
            _ => left == right,
        }
    }

    fn order(left: &QwebValue, right: &QwebValue) -> Result<Ordering, QwebError> {
        let ordering = match (left, right) {
            (
                QwebValue::Text(left) | QwebValue::Markup(left),
                QwebValue::Text(right) | QwebValue::Markup(right),
            ) => Some(left.cmp(right)),
            (QwebValue::Date(left), QwebValue::Date(right)) => Some(left.cmp(right)),
            (QwebValue::DateTime(left), QwebValue::DateTime(right)) => Some(left.cmp(right)),
            (QwebValue::Integer(left), QwebValue::Integer(right)) => Some(left.cmp(right)),
            _ => match (
                ValueArithmetic::to_decimal(left),
                ValueArithmetic::to_decimal(right),
            ) {
                (Some(left), Some(right)) => Some(left.cmp(&right)),
                _ => ValueArithmetic::to_float(left)
                    .zip(ValueArithmetic::to_float(right))
                    .and_then(|(left, right)| left.partial_cmp(&right)),
            },
        };
        ordering.ok_or_else(|| {
            QwebError::evaluation(format!(
                "'<' not supported between instances of '{}' and '{}'",
                left.type_name(),
                right.type_name()
            ))
        })
    }

    fn contains(container: &QwebValue, item: &QwebValue) -> Result<bool, QwebError> {
        Ok(match (container, item) {
            (
                QwebValue::Text(text) | QwebValue::Markup(text),
                QwebValue::Text(part) | QwebValue::Markup(part),
            ) => text.contains(part.as_ref()),
            (QwebValue::List(items), item) => {
                items.iter().any(|candidate| Self::equal(candidate, item))
            }
            (QwebValue::Dict(entries), key) => entries
                .iter()
                .any(|(candidate, _)| Self::equal(candidate, key)),
            (QwebValue::Records(records), QwebValue::Records(item)) => {
                records.model == item.model && item.ids.iter().all(|id| records.ids.contains(id))
            }
            (container, _) => {
                return Err(QwebError::evaluation(format!(
                    "argument of type '{}' is not iterable",
                    container.type_name()
                )));
            }
        })
    }

    /// `is`: the same singleton (`None`, `True`, `False`) or an equal value of the same type.
    fn identical(left: &QwebValue, right: &QwebValue) -> bool {
        std::mem::discriminant(left) == std::mem::discriminant(right) && left == right
    }
}
