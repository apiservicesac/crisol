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
            | FieldKind::Selection(_) => ColumnValues::Text(Vec::new()),
            FieldKind::Boolean => ColumnValues::Boolean(Vec::new()),
            FieldKind::Integer | FieldKind::Many2one { .. } => ColumnValues::Integer(Vec::new()),
            FieldKind::Float => ColumnValues::Float(Vec::new()),
            FieldKind::Monetary => ColumnValues::Decimal(Vec::new()),
            FieldKind::Date => ColumnValues::Date(Vec::new()),
            FieldKind::DateTime => ColumnValues::DateTime(Vec::new()),
            FieldKind::Json | FieldKind::Properties => ColumnValues::Json(Vec::new()),
            FieldKind::One2many { .. } | FieldKind::Many2many { .. } => {
                return Err(OrmError::Binding(format!(
                    "`{}` fields have no column",
                    kind.type_name()
                )));
            }
        })
    }

    /// The column of a field: translatable fields bind `jsonb` translations.
    pub fn for_field(field: &FieldDefinition) -> Result<Self, OrmError> {
        if field.translation.is_translated() {
            return Ok(ColumnValues::Json(Vec::new()));
        }
        Self::for_kind(&field.kind)
    }

    pub fn ids(ids: &[i64]) -> Self {
        ColumnValues::Integer(ids.iter().copied().map(Some).collect())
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
            (ColumnValues::Boolean(values), Value::Null) => values.push(None),
            (ColumnValues::Boolean(values), Value::Boolean(flag)) => values.push(Some(*flag)),
            (ColumnValues::Integer(values), Value::Null) => values.push(None),
            (ColumnValues::Integer(values), Value::Integer(number)) => values.push(Some(*number)),
            (ColumnValues::Float(values), Value::Null) => values.push(None),
            (ColumnValues::Float(values), Value::Float(number)) => values.push(Some(*number)),
            (ColumnValues::Float(values), Value::Integer(number)) => {
                values.push(Some(*number as f64))
            }
            (ColumnValues::Decimal(values), Value::Null) => values.push(None),
            (ColumnValues::Decimal(values), Value::Decimal(number)) => values.push(Some(*number)),
            (ColumnValues::Decimal(values), Value::Integer(number)) => {
                values.push(Some(Decimal::from(*number)))
            }
            (ColumnValues::Decimal(values), Value::Float(number)) => {
                values.push(Some(Decimal::try_from(*number).map_err(|_| mismatch())?))
            }
            (ColumnValues::Decimal(values), Value::Text(text)) => {
                values.push(Some(text.parse::<Decimal>().map_err(|_| mismatch())?))
            }
            (ColumnValues::Text(values), Value::Null) => values.push(None),
            (ColumnValues::Text(values), Value::Text(text)) => values.push(Some(text.clone())),
            (ColumnValues::Date(values), Value::Null) => values.push(None),
            (ColumnValues::Date(values), Value::Date(date)) => values.push(Some(*date)),
            (ColumnValues::Date(values), Value::Text(text)) => {
                values.push(Some(text.parse::<NaiveDate>().map_err(|_| mismatch())?))
            }
            (ColumnValues::DateTime(values), Value::Null) => values.push(None),
            (ColumnValues::DateTime(values), Value::DateTime(moment)) => values.push(Some(*moment)),
            (ColumnValues::DateTime(values), Value::Text(text)) => {
                let moment = DateTime::parse_from_rfc3339(text)
                    .map(|moment| moment.with_timezone(&Utc))
                    .or_else(|_| {
                        NaiveDateTime::parse_from_str(text, ServerDateFormat::DATETIME)
                            .map(|moment| moment.and_utc())
                    })
                    .map_err(|_| mismatch())?;
                values.push(Some(moment))
            }
            (ColumnValues::Json(values), Value::Null) => values.push(None),
            (ColumnValues::Json(values), other) => values.push(Some(other.to_json())),
            _ => return Err(mismatch()),
        }
        Ok(())
    }

    pub fn len(&self) -> usize {
        match self {
            ColumnValues::Boolean(values) => values.len(),
            ColumnValues::Integer(values) => values.len(),
            ColumnValues::Float(values) => values.len(),
            ColumnValues::Decimal(values) => values.len(),
            ColumnValues::Text(values) => values.len(),
            ColumnValues::Date(values) => values.len(),
            ColumnValues::DateTime(values) => values.len(),
            ColumnValues::Json(values) => values.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn bind_scalar(self, arguments: &mut PgArguments) -> Result<(), OrmError> {
        let bound = match self {
            ColumnValues::Boolean(values) => arguments.add(values.into_iter().next().flatten()),
            ColumnValues::Integer(values) => arguments.add(values.into_iter().next().flatten()),
            ColumnValues::Float(values) => arguments.add(values.into_iter().next().flatten()),
            ColumnValues::Decimal(values) => arguments.add(values.into_iter().next().flatten()),
            ColumnValues::Text(values) => arguments.add(values.into_iter().next().flatten()),
            ColumnValues::Date(values) => arguments.add(values.into_iter().next().flatten()),
            ColumnValues::DateTime(values) => arguments.add(values.into_iter().next().flatten()),
            ColumnValues::Json(values) => arguments.add(values.into_iter().next().flatten()),
        };
        bound.map_err(|error| OrmError::Binding(error.to_string()))
    }

    pub fn bind_array(self, arguments: &mut PgArguments) -> Result<(), OrmError> {
        let bound = match self {
            ColumnValues::Boolean(values) => arguments.add(values),
            ColumnValues::Integer(values) => arguments.add(values),
            ColumnValues::Float(values) => arguments.add(values),
            ColumnValues::Decimal(values) => arguments.add(values),
            ColumnValues::Text(values) => arguments.add(values),
            ColumnValues::Date(values) => arguments.add(values),
            ColumnValues::DateTime(values) => arguments.add(values),
            ColumnValues::Json(values) => arguments.add(values),
        };
        bound.map_err(|error| OrmError::Binding(error.to_string()))
    }

    fn type_label(&self) -> &'static str {
        match self {
            ColumnValues::Boolean(_) => "boolean",
            ColumnValues::Integer(_) => "integer",
            ColumnValues::Float(_) => "float",
            ColumnValues::Decimal(_) => "decimal",
            ColumnValues::Text(_) => "text",
            ColumnValues::Date(_) => "date",
            ColumnValues::DateTime(_) => "datetime",
            ColumnValues::Json(_) => "json",
        }
    }
}
