use crisol_expression::ExpressionLiteral;
use std::sync::Arc;

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;

use crate::{QwebLambda, QwebRecords};

/// A value of a QWeb expression. `Markup` is HTML that is output as it is;
/// every other value is escaped when output.
#[derive(Debug, Clone, PartialEq)]
pub enum QwebValue {
    None,
    Boolean(bool),
    Integer(i64),
    Float(f64),
    Decimal(Decimal),
    Text(Arc<str>),
    Markup(Arc<str>),
    Date(NaiveDate),
    DateTime(DateTime<Utc>),
    List(Arc<Vec<QwebValue>>),
    /// Python dict: keys in insertion order.
    Dict(Arc<Vec<(QwebValue, QwebValue)>>),
    Records(QwebRecords),
    Lambda(Arc<QwebLambda>),
    /// A module given to expressions, such as `time`.
    Module(Arc<str>),
}

impl QwebValue {
    pub fn markup(html: impl Into<Arc<str>>) -> Self {
        Self::Markup(html.into())
    }

    pub fn list(items: Vec<QwebValue>) -> Self {
        Self::List(Arc::new(items))
    }

    pub fn dict(entries: Vec<(QwebValue, QwebValue)>) -> Self {
        Self::Dict(Arc::new(entries))
    }

    /// Python's truth value.
    pub fn is_truthy(&self) -> bool {
        match self {
            Self::None => false,
            Self::Boolean(flag) => *flag,
            Self::Integer(number) => *number != 0,
            Self::Float(number) => *number != 0.0,
            Self::Decimal(number) => !number.is_zero(),
            Self::Text(text) | Self::Markup(text) => !text.is_empty(),
            Self::List(items) => !items.is_empty(),
            Self::Dict(entries) => !entries.is_empty(),
            Self::Records(records) => !records.is_empty(),
            Self::Date(_) | Self::DateTime(_) | Self::Lambda(_) | Self::Module(_) => true,
        }
    }

    /// `None` or `False`: what `t-out` and `t-field` replace by the
    /// element's default content.
    pub fn is_none_or_false(&self) -> bool {
        matches!(self, Self::None | Self::Boolean(false))
    }

    pub fn as_text(&self) -> Option<&str> {
        match self {
            Self::Text(text) | Self::Markup(text) => Some(text),
            _ => None,
        }
    }

    pub fn as_integer(&self) -> Option<i64> {
        match self {
            Self::Integer(number) => Some(*number),
            Self::Boolean(flag) => Some(i64::from(*flag)),
            _ => None,
        }
    }

    /// The value of a key of a dict.
    pub fn get(&self, key: &str) -> Option<&QwebValue> {
        match self {
            Self::Dict(entries) => entries
                .iter()
                .find(|(entry_key, _)| entry_key.as_text() == Some(key))
                .map(|(_, value)| value),
            _ => None,
        }
    }

    /// Python's type name, for error messages.
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::None => "NoneType",
            Self::Boolean(_) => "bool",
            Self::Integer(_) => "int",
            Self::Float(_) => "float",
            Self::Decimal(_) => "Decimal",
            Self::Text(_) => "str",
            Self::Markup(_) => "Markup",
            Self::Date(_) => "date",
            Self::DateTime(_) => "datetime",
            Self::List(_) => "list",
            Self::Dict(_) => "dict",
            Self::Records(_) => "recordset",
            Self::Lambda(_) => "function",
            Self::Module(_) => "module",
        }
    }
}

impl From<&str> for QwebValue {
    fn from(text: &str) -> Self {
        Self::Text(Arc::from(text))
    }
}

impl From<String> for QwebValue {
    fn from(text: String) -> Self {
        Self::Text(Arc::from(text))
    }
}

impl From<&ExpressionLiteral> for QwebValue {
    fn from(literal: &ExpressionLiteral) -> Self {
        match literal {
            ExpressionLiteral::None => Self::None,
            ExpressionLiteral::Boolean(flag) => Self::Boolean(*flag),
            ExpressionLiteral::Integer(number) => Self::Integer(*number),
            ExpressionLiteral::Float(number) => Self::Float(*number),
            ExpressionLiteral::Text(text) => Self::from(text.as_str()),
        }
    }
}

impl From<bool> for QwebValue {
    fn from(flag: bool) -> Self {
        Self::Boolean(flag)
    }
}

impl From<i64> for QwebValue {
    fn from(number: i64) -> Self {
        Self::Integer(number)
    }
}

impl From<QwebRecords> for QwebValue {
    fn from(records: QwebRecords) -> Self {
        Self::Records(records)
    }
}
