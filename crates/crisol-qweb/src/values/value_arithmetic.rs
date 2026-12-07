use rust_decimal::Decimal;
use rust_decimal::prelude::{FromPrimitive, ToPrimitive};

use crate::{BinaryOperator, HtmlEscaper, QwebError, QwebValue, TextFormatter};

/// Python's arithmetic on values: numbers (`int`, `float`, `Decimal`),
/// string concatenation, repetition and `%` formatting, list concatenation.
pub struct ValueArithmetic;

impl ValueArithmetic {
    pub fn apply(
        operator: BinaryOperator,
        left: &QwebValue,
        right: &QwebValue,
    ) -> Result<QwebValue, QwebError> {
        match (operator, left, right) {
            (BinaryOperator::Add, QwebValue::Text(left), QwebValue::Text(right)) => {
                Ok(QwebValue::from(format!("{left}{right}")))
            }
            (BinaryOperator::Add, QwebValue::Markup(left), QwebValue::Markup(right)) => {
                Ok(QwebValue::markup(format!("{left}{right}")))
            }
            (BinaryOperator::Add, QwebValue::Markup(left), QwebValue::Text(right)) => Ok(
                QwebValue::markup(format!("{left}{}", HtmlEscaper::escape(right))),
            ),
            (BinaryOperator::Add, QwebValue::Text(left), QwebValue::Markup(right)) => Ok(
                QwebValue::markup(format!("{}{right}", HtmlEscaper::escape(left))),
            ),
            (BinaryOperator::Add, QwebValue::List(left), QwebValue::List(right)) => Ok(
                QwebValue::list(left.iter().chain(right.iter()).cloned().collect()),
            ),
            (BinaryOperator::Multiply, QwebValue::Text(text), QwebValue::Integer(count))
            | (BinaryOperator::Multiply, QwebValue::Integer(count), QwebValue::Text(text)) => Ok(
                QwebValue::from(text.repeat(usize::try_from(*count).unwrap_or_default())),
            ),
            (BinaryOperator::Modulo, QwebValue::Text(template), arguments) => {
                Ok(QwebValue::from(TextFormatter::format(template, arguments)?))
            }
            (operator, left, right) => Self::numeric(operator, left, right).ok_or_else(|| {
                QwebError::evaluation(format!(
                    "unsupported operand types for {}: '{}' and '{}'",
                    Self::symbol(operator),
                    left.type_name(),
                    right.type_name()
                ))
            })?,
        }
    }

    fn numeric(
        operator: BinaryOperator,
        left: &QwebValue,
        right: &QwebValue,
    ) -> Option<Result<QwebValue, QwebError>> {
        match (left, right) {
            (
                QwebValue::Integer(_) | QwebValue::Boolean(_),
                QwebValue::Integer(_) | QwebValue::Boolean(_),
            ) => Some(Self::integers(
                operator,
                left.as_integer()?,
                right.as_integer()?,
            )),
            (QwebValue::Float(_), _) | (_, QwebValue::Float(_)) => Some(Self::floats(
                operator,
                Self::to_float(left)?,
                Self::to_float(right)?,
            )),
            (QwebValue::Decimal(_), _) | (_, QwebValue::Decimal(_)) => Some(Self::decimals(
                operator,
                Self::to_decimal(left)?,
                Self::to_decimal(right)?,
            )),
            _ => None,
        }
    }

    fn integers(operator: BinaryOperator, left: i64, right: i64) -> Result<QwebValue, QwebError> {
        let overflow = || QwebError::evaluation("integer overflow");
        let value = match operator {
            BinaryOperator::Add => left.checked_add(right).ok_or_else(overflow)?,
            BinaryOperator::Subtract => left.checked_sub(right).ok_or_else(overflow)?,
            BinaryOperator::Multiply => left.checked_mul(right).ok_or_else(overflow)?,
            BinaryOperator::Divide => return Self::floats(operator, left as f64, right as f64),
            BinaryOperator::FloorDivide => {
                Self::nonzero(right)?;
                left.div_euclid(right) - i64::from(right < 0 && left.rem_euclid(right) != 0)
            }
            BinaryOperator::Modulo => {
                Self::nonzero(right)?;
                let remainder = left.rem_euclid(right);
                if right < 0 && remainder != 0 {
                    remainder + right
                } else {
                    remainder
                }
            }
            BinaryOperator::Power => match u32::try_from(right) {
                Ok(exponent) => left.checked_pow(exponent).ok_or_else(overflow)?,
                Err(_) => return Self::floats(operator, left as f64, right as f64),
            },
        };
        Ok(QwebValue::Integer(value))
    }

    fn floats(operator: BinaryOperator, left: f64, right: f64) -> Result<QwebValue, QwebError> {
        let value = match operator {
            BinaryOperator::Add => left + right,
            BinaryOperator::Subtract => left - right,
            BinaryOperator::Multiply => left * right,
            BinaryOperator::Divide => {
                Self::nonzero_float(right)?;
                left / right
            }
            BinaryOperator::FloorDivide => {
                Self::nonzero_float(right)?;
                (left / right).floor()
            }
            BinaryOperator::Modulo => {
                Self::nonzero_float(right)?;
                left - right * (left / right).floor()
            }
            BinaryOperator::Power => left.powf(right),
        };
        Ok(QwebValue::Float(value))
    }

    fn decimals(
        operator: BinaryOperator,
        left: Decimal,
        right: Decimal,
    ) -> Result<QwebValue, QwebError> {
        let overflow = || QwebError::evaluation("decimal overflow");
        let zero = || QwebError::evaluation("division by zero");
        let value = match operator {
            BinaryOperator::Add => left.checked_add(right).ok_or_else(overflow)?,
            BinaryOperator::Subtract => left.checked_sub(right).ok_or_else(overflow)?,
            BinaryOperator::Multiply => left.checked_mul(right).ok_or_else(overflow)?,
            BinaryOperator::Divide => left.checked_div(right).ok_or_else(zero)?,
            BinaryOperator::FloorDivide => left.checked_div(right).ok_or_else(zero)?.floor(),
            BinaryOperator::Modulo => left.checked_rem(right).ok_or_else(zero)?,
            BinaryOperator::Power => {
                return Self::floats(
                    operator,
                    left.to_f64().unwrap_or_default(),
                    right.to_f64().unwrap_or_default(),
                );
            }
        };
        Ok(QwebValue::Decimal(value))
    }

    pub fn to_float(value: &QwebValue) -> Option<f64> {
        match value {
            QwebValue::Integer(number) => Some(*number as f64),
            QwebValue::Boolean(flag) => Some(f64::from(u8::from(*flag))),
            QwebValue::Float(number) => Some(*number),
            QwebValue::Decimal(number) => number.to_f64(),
            _ => None,
        }
    }

    pub fn to_decimal(value: &QwebValue) -> Option<Decimal> {
        match value {
            QwebValue::Integer(number) => Some(Decimal::from(*number)),
            QwebValue::Boolean(flag) => Some(Decimal::from(u8::from(*flag))),
            QwebValue::Float(number) => Decimal::from_f64(*number),
            QwebValue::Decimal(number) => Some(*number),
            _ => None,
        }
    }

    fn nonzero(divisor: i64) -> Result<(), QwebError> {
        match divisor {
            0 => Err(QwebError::evaluation("division by zero")),
            _ => Ok(()),
        }
    }

    fn nonzero_float(divisor: f64) -> Result<(), QwebError> {
        match divisor == 0.0 {
            true => Err(QwebError::evaluation("division by zero")),
            false => Ok(()),
        }
    }

    fn symbol(operator: BinaryOperator) -> &'static str {
        match operator {
            BinaryOperator::Add => "+",
            BinaryOperator::Subtract => "-",
            BinaryOperator::Multiply => "*",
            BinaryOperator::Divide => "/",
            BinaryOperator::FloorDivide => "//",
            BinaryOperator::Modulo => "%",
            BinaryOperator::Power => "**",
        }
    }
}
