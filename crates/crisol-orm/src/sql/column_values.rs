use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use crisol_core::{FieldDefinition, FieldKind, ServerDateFormat, Value};
use rust_decimal::Decimal;
use sqlx::Arguments;
use sqlx::postgres::PgArguments;

use crate::OrmError;

/// Typed values of one column. Bound as a scalar (first value) or as a
/// PostgreSQL array, which is how Crisol inserts and updates in bulk with `unnest`.
#[derive(Debug, Clone)]
pub enum ColumnValues {
    Boolean(Vec<Option<bool>>),
    Integer(Vec<Option<i64>>),
    Float(Vec<Option<f64>>),
    Decimal(Vec<Option<Decimal>>),
    Text(Vec<Option<String>>),
    Date(Vec<Option<NaiveDate>>),
    DateTime(Vec<Option<DateTime<Utc>>>),
    Json(Vec<Option<serde_json::Value>>),
}

impl ColumnValues {
    pub fn for_kind(kind: &FieldKind) -> Result<Self, OrmError> {
        Ok(match kind {
            FieldKind::Char
            | FieldKind::Text
            | FieldKind::Html
            | FieldKind::Binary
            | FieldKind::Image { .. }
            | FieldKind::Selection(_) => Self::Text(Vec::new()),
            FieldKind::Boolean => Self::Boolean(Vec::new()),
            FieldKind::Integer | FieldKind::Many2one { .. } => Self::Integer(Vec::new()),
            FieldKind::Float => Self::Float(Vec::new()),
            FieldKind::Monetary => Self::Decimal(Vec::new()),
            FieldKind::Date => Self::Date(Vec::new()),
            FieldKind::DateTime => Self::DateTime(Vec::new()),
            FieldKind::Json | FieldKind::Properties => Self::Json(Vec::new()),
            FieldKind::One2many { .. } | FieldKind::Many2many { .. } => {
                return Err(OrmError::Binding(format!(
                    "`{}` fields have no column",
                    kind.type_name()
                )));
            }
        })
    }

    /// The column of a field: translatable fields bind `jsonb` translations.
    pub(crate) fn for_field(field: &FieldDefinition) -> Result<Self, OrmError> {
        if field.translation.is_translated() {
            return Ok(Self::Json(Vec::new()));
        }
        Self::for_kind(&field.kind)
    }

    pub fn ids(ids: &[i64]) -> Self {
        Self::Integer(ids.iter().copied().map(Some).collect())
    }

    pub fn single(kind: &FieldKind, value: &Value) -> Result<Self, OrmError> {
        let mut values = Self::for_kind(kind)?;
        values.push(value)?;
        Ok(values)
    }

    /// Appends a value, converting compatible representations (e.g. an integer into a decimal).
    pub fn push(&mut self, value: &Value) -> Result<(), OrmError> {
        let type_label = self.type_label();
        let mismatch = || {
            OrmError::Binding(format!(
                "value {value:?} does not fit column type {type_label}"
            ))
        };
        match (&mut *self, value) {
            (Self::Boolean(values), Value::Null) => values.push(None),
            (Self::Boolean(values), Value::Boolean(flag)) => values.push(Some(*flag)),
            (Self::Integer(values), Value::Null) => values.push(None),
            (Self::Integer(values), Value::Integer(number)) => values.push(Some(*number)),
            (Self::Float(values), Value::Null) => values.push(None),
            (Self::Float(values), Value::Float(number)) => values.push(Some(*number)),
            (Self::Float(values), Value::Integer(number)) => values.push(Some(*number as f64)),
            (Self::Decimal(values), Value::Null) => values.push(None),
            (Self::Decimal(values), Value::Decimal(number)) => values.push(Some(*number)),
            (Self::Decimal(values), Value::Integer(number)) => {
                values.push(Some(Decimal::from(*number)))
            }
            (Self::Decimal(values), Value::Float(number)) => {
                values.push(Some(Decimal::try_from(*number).map_err(|_| mismatch())?))
            }
            (Self::Decimal(values), Value::Text(text)) => {
                values.push(Some(text.parse::<Decimal>().map_err(|_| mismatch())?))
            }
            (Self::Text(values), Value::Null) => values.push(None),
            (Self::Text(values), Value::Text(text)) => values.push(Some(text.clone())),
            (Self::Date(values), Value::Null) => values.push(None),
            (Self::Date(values), Value::Date(date)) => values.push(Some(*date)),
            (Self::Date(values), Value::Text(text)) => {
                values.push(Some(text.parse::<NaiveDate>().map_err(|_| mismatch())?))
            }
            (Self::DateTime(values), Value::Null) => values.push(None),
            (Self::DateTime(values), Value::DateTime(moment)) => values.push(Some(*moment)),
            (Self::DateTime(values), Value::Text(text)) => {
                let moment = DateTime::parse_from_rfc3339(text)
                    .map(|moment| moment.with_timezone(&Utc))
                    .or_else(|_| {
                        NaiveDateTime::parse_from_str(text, ServerDateFormat::DATETIME)
                            .map(|moment| moment.and_utc())
                    })
                    .map_err(|_| mismatch())?;
                values.push(Some(moment))
            }
            (Self::Json(values), Value::Null) => values.push(None),
            (Self::Json(values), other) => values.push(Some(other.to_json())),
            _ => return Err(mismatch()),
        }
        Ok(())
    }

    pub fn len(&self) -> usize {
        match self {
            Self::Boolean(values) => values.len(),
            Self::Integer(values) => values.len(),
            Self::Float(values) => values.len(),
            Self::Decimal(values) => values.len(),
            Self::Text(values) => values.len(),
            Self::Date(values) => values.len(),
            Self::DateTime(values) => values.len(),
            Self::Json(values) => values.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub(crate) fn bind_scalar(self, arguments: &mut PgArguments) -> Result<(), OrmError> {
        let bound = match self {
            Self::Boolean(values) => arguments.add(values.into_iter().next().flatten()),
            Self::Integer(values) => arguments.add(values.into_iter().next().flatten()),
            Self::Float(values) => arguments.add(values.into_iter().next().flatten()),
            Self::Decimal(values) => arguments.add(values.into_iter().next().flatten()),
            Self::Text(values) => arguments.add(values.into_iter().next().flatten()),
            Self::Date(values) => arguments.add(values.into_iter().next().flatten()),
            Self::DateTime(values) => arguments.add(values.into_iter().next().flatten()),
            Self::Json(values) => arguments.add(values.into_iter().next().flatten()),
        };
        bound.map_err(|error| OrmError::Binding(error.to_string()))
    }

    pub(crate) fn bind_array(self, arguments: &mut PgArguments) -> Result<(), OrmError> {
        let bound = match self {
            Self::Boolean(values) => arguments.add(values),
            Self::Integer(values) => arguments.add(values),
            Self::Float(values) => arguments.add(values),
            Self::Decimal(values) => arguments.add(values),
            Self::Text(values) => arguments.add(values),
            Self::Date(values) => arguments.add(values),
            Self::DateTime(values) => arguments.add(values),
            Self::Json(values) => arguments.add(values),
        };
        bound.map_err(|error| OrmError::Binding(error.to_string()))
    }

    fn type_label(&self) -> &'static str {
        match self {
            Self::Boolean(_) => "boolean",
            Self::Integer(_) => "integer",
            Self::Float(_) => "float",
            Self::Decimal(_) => "decimal",
            Self::Text(_) => "text",
            Self::Date(_) => "date",
            Self::DateTime(_) => "datetime",
            Self::Json(_) => "json",
        }
    }
}
