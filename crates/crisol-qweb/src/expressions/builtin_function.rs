use crisol_expression::{BinaryOperator, ComparisonOperator};
use std::cmp::Ordering;

use rust_decimal::prelude::ToPrimitive;

use crate::{QwebError, QwebValue, ValueArithmetic, ValueComparison, ValueDisplay, ValueIterator};

/// The Python builtins templates may call: `len`, `range`, `str`, `int`,
/// `float`, `bool`, `round`, `abs`, `min`, `max`, `sum`, `any`, `all`,
/// `list`, `enumerate`, `zip`, `repr` and `sorted` (without `key`).
pub(crate) struct BuiltinFunction;

impl BuiltinFunction {
    pub(crate) const NAMES: [&'static str; 18] = [
        "len",
        "range",
        "str",
        "int",
        "float",
        "bool",
        "round",
        "abs",
        "min",
        "max",
        "sum",
        "any",
        "all",
        "list",
        "enumerate",
        "zip",
        "repr",
        "sorted",
    ];

    pub(crate) fn is_builtin(name: &str) -> bool {
        Self::NAMES.contains(&name)
    }

    pub(crate) fn call(
        name: &str,
        arguments: &[QwebValue],
        keywords: &[(String, QwebValue)],
    ) -> Result<QwebValue, QwebError> {
        let first = || {
            arguments.first().ok_or_else(|| {
                QwebError::evaluation(format!("{name}() takes at least one argument"))
            })
        };
        match name {
            "len" => Self::length(first()?),
            "range" => Self::range(arguments),
            "str" => Ok(QwebValue::from(
                arguments
                    .first()
                    .map(ValueDisplay::text)
                    .unwrap_or_default(),
            )),
            "repr" => Ok(QwebValue::from(ValueDisplay::repr(first()?))),
            "int" => Self::integer(first()?),
            "float" => Self::float(first()?),
            "bool" => Ok(QwebValue::Boolean(
                arguments.first().is_some_and(QwebValue::is_truthy),
            )),
            "round" => Self::round(
                first()?,
                arguments
                    .get(1)
                    .or_else(|| Self::keyword(keywords, "ndigits")),
            ),
            "abs" => Self::absolute(first()?),
            "min" => Self::extreme(arguments, ComparisonOperator::Less),
            "max" => Self::extreme(arguments, ComparisonOperator::Greater),
            "sum" => {
                let start = arguments
                    .get(1)
                    .or_else(|| Self::keyword(keywords, "start"))
                    .cloned()
                    .unwrap_or(QwebValue::Integer(0));
                ValueIterator::items(first()?)?
                    .iter()
                    .try_fold(start, |total, item| {
                        ValueArithmetic::apply(BinaryOperator::Add, &total, item)
                    })
            }
            "any" => Ok(QwebValue::Boolean(
                ValueIterator::items(first()?)?
                    .iter()
                    .any(QwebValue::is_truthy),
            )),
            "all" => Ok(QwebValue::Boolean(
                ValueIterator::items(first()?)?
                    .iter()
                    .all(QwebValue::is_truthy),
            )),
            "list" => Ok(QwebValue::list(match arguments.first() {
                Some(value) => ValueIterator::items(value)?,
                None => Vec::new(),
            })),
            "enumerate" => Ok(QwebValue::list(
                ValueIterator::items(first()?)?
                    .into_iter()
                    .enumerate()
                    .map(|(index, item)| {
                        QwebValue::list(vec![QwebValue::Integer(index as i64), item])
                    })
                    .collect(),
            )),
            "zip" => {
                let columns = arguments
                    .iter()
                    .map(ValueIterator::items)
                    .collect::<Result<Vec<_>, _>>()?;
                let length = columns.iter().map(Vec::len).min().unwrap_or_default();
                Ok(QwebValue::list(
                    (0..length)
                        .map(|row| {
                            QwebValue::list(
                                columns.iter().map(|column| column[row].clone()).collect(),
                            )
                        })
                        .collect(),
                ))
            }
            "sorted" => {
                if Self::keyword(keywords, "key").is_some() {
                    return Err(QwebError::evaluation(
                        "sorted() with a key is only available on recordsets",
                    ));
                }
                let mut items = ValueIterator::items(first()?)?;
                Self::sort(&mut items)?;
                if Self::keyword(keywords, "reverse").is_some_and(QwebValue::is_truthy) {
                    items.reverse();
                }
                Ok(QwebValue::list(items))
            }
            other => Err(QwebError::evaluation(format!(
                "name '{other}' is not defined"
            ))),
        }
    }

    /// Sorts values in Python's order; mixed types that cannot be compared fail.
    fn sort(items: &mut [QwebValue]) -> Result<(), QwebError> {
        let mut failure = None;
        items.sort_by(|left, right| {
            match ValueComparison::compare(ComparisonOperator::Less, left, right) {
                Ok(true) => Ordering::Less,
                Ok(false) if ValueComparison::equal(left, right) => Ordering::Equal,
                Ok(false) => Ordering::Greater,
                Err(error) => {
                    failure = Some(error);
                    Ordering::Equal
                }
            }
        });
        match failure {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn keyword<'a>(keywords: &'a [(String, QwebValue)], name: &str) -> Option<&'a QwebValue> {
        keywords
            .iter()
            .find(|(keyword, _)| keyword == name)
            .map(|(_, value)| value)
    }

    fn length(value: &QwebValue) -> Result<QwebValue, QwebError> {
        let length = match value {
            QwebValue::Text(text) | QwebValue::Markup(text) => text.chars().count(),
            QwebValue::List(items) => items.len(),
            QwebValue::Dict(entries) => entries.len(),
            QwebValue::Records(records) => records.len(),
            other => {
                return Err(QwebError::evaluation(format!(
                    "object of type '{}' has no len()",
                    other.type_name()
                )));
            }
        };
        Ok(QwebValue::Integer(length as i64))
    }

    fn range(arguments: &[QwebValue]) -> Result<QwebValue, QwebError> {
        let numbers = arguments
            .iter()
            .map(|argument| {
                argument.as_integer().ok_or_else(|| {
                    QwebError::evaluation(format!(
                        "'{}' object cannot be interpreted as an integer",
                        argument.type_name()
                    ))
                })
            })
            .collect::<Result<Vec<i64>, _>>()?;
        let (start, stop, step) = match numbers.as_slice() {
            [stop] => (0, *stop, 1),
            [start, stop] => (*start, *stop, 1),
            [start, stop, step] => (*start, *stop, *step),
            _ => return Err(QwebError::evaluation("range() takes 1 to 3 arguments")),
        };
        if step == 0 {
            return Err(QwebError::evaluation("range() arg 3 must not be zero"));
        }
        let mut items = Vec::new();
        let mut current = start;
        while (step > 0 && current < stop) || (step < 0 && current > stop) {
            items.push(QwebValue::Integer(current));
            current += step;
        }
        Ok(QwebValue::list(items))
    }

    fn integer(value: &QwebValue) -> Result<QwebValue, QwebError> {
        let invalid = || {
            QwebError::evaluation(format!(
                "invalid literal for int(): {}",
                ValueDisplay::repr(value)
            ))
        };
        Ok(QwebValue::Integer(match value {
            QwebValue::Text(text) => text.trim().parse().map_err(|_| invalid())?,
            QwebValue::Float(number) => number.trunc() as i64,
            QwebValue::Decimal(number) => number.trunc().to_i64().ok_or_else(invalid)?,
            other => other.as_integer().ok_or_else(invalid)?,
        }))
    }

    fn float(value: &QwebValue) -> Result<QwebValue, QwebError> {
        let invalid = || {
            QwebError::evaluation(format!(
                "could not convert {} to float",
                ValueDisplay::repr(value)
            ))
        };
        Ok(QwebValue::Float(match value {
            QwebValue::Text(text) => text.trim().parse().map_err(|_| invalid())?,
            other => ValueArithmetic::to_float(other).ok_or_else(invalid)?,
        }))
    }

    fn round(value: &QwebValue, digits: Option<&QwebValue>) -> Result<QwebValue, QwebError> {
        let digits = digits.and_then(QwebValue::as_integer);
        match (value, digits) {
            (QwebValue::Integer(_), _) => Ok(value.clone()),
            (QwebValue::Decimal(number), digits) => Ok(QwebValue::Decimal(
                number.round_dp(u32::try_from(digits.unwrap_or_default()).unwrap_or_default()),
            )),
            (other, digits) => {
                let number = ValueArithmetic::to_float(other).ok_or_else(|| {
                    QwebError::evaluation(format!(
                        "type {} doesn't define __round__",
                        other.type_name()
                    ))
                })?;
                match digits {
                    None => Ok(QwebValue::Integer(number.round_ties_even() as i64)),
                    Some(digits) => {
                        let factor = 10f64.powi(i32::try_from(digits).unwrap_or_default());
                        Ok(QwebValue::Float(
                            (number * factor).round_ties_even() / factor,
                        ))
                    }
                }
            }
        }
    }

    fn absolute(value: &QwebValue) -> Result<QwebValue, QwebError> {
        Ok(match value {
            QwebValue::Integer(number) => QwebValue::Integer(number.abs()),
            QwebValue::Float(number) => QwebValue::Float(number.abs()),
            QwebValue::Decimal(number) => QwebValue::Decimal(number.abs()),
            other => {
                return Err(QwebError::evaluation(format!(
                    "bad operand type for abs(): '{}'",
                    other.type_name()
                )));
            }
        })
    }

    fn extreme(
        arguments: &[QwebValue],
        operator: ComparisonOperator,
    ) -> Result<QwebValue, QwebError> {
        let items = match arguments {
            [single] => ValueIterator::items(single)?,
            several => several.to_vec(),
        };
        let mut best: Option<QwebValue> = None;
        for item in items {
            best = Some(match best {
                Some(current) if !ValueComparison::compare(operator, &item, &current)? => current,
                _ => item,
            });
        }
        best.ok_or_else(|| QwebError::evaluation("min() / max() arg is an empty sequence"))
    }
}
