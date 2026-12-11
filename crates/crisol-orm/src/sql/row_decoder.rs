use chrono::{DateTime, NaiveDate, Utc};
use crisol_core::{FieldDefinition, FieldKind, Value};
use rust_decimal::Decimal;
use sqlx::Row;
use sqlx::postgres::PgRow;

use super::TranslatedText;
use crate::OrmError;

/// Reads one column of a row into a `Value` according to the field kind.
pub(crate) struct RowDecoder;

impl RowDecoder {
    /// Decodes a field's column; translatable fields give the text in `language`.
    pub(crate) fn decode_field(
        row: &PgRow,
        index: usize,
        field: &FieldDefinition,
        language: &str,
    ) -> Result<Value, OrmError> {
        if field.translation.is_translated() {
            let stored = row.try_get::<Option<serde_json::Value>, _>(index)?;
            return Ok(TranslatedText::pick(stored, language));
        }
        Self::decode(row, index, &field.kind)
    }

    pub(crate) fn decode(row: &PgRow, index: usize, kind: &FieldKind) -> Result<Value, OrmError> {
        Ok(match kind {
            FieldKind::Char
            | FieldKind::Text
            | FieldKind::Html
            | FieldKind::Binary
            | FieldKind::Image { .. }
            | FieldKind::Selection(_) => {
                Self::wrap(row.try_get::<Option<String>, _>(index)?, Value::Text)
            }
            FieldKind::Boolean => {
                Self::wrap(row.try_get::<Option<bool>, _>(index)?, Value::Boolean)
            }
            FieldKind::Integer | FieldKind::Many2one { .. } => {
                Self::wrap(row.try_get::<Option<i64>, _>(index)?, Value::Integer)
            }
            FieldKind::Float => Self::wrap(row.try_get::<Option<f64>, _>(index)?, Value::Float),
            FieldKind::Monetary => {
                Self::wrap(row.try_get::<Option<Decimal>, _>(index)?, Value::Decimal)
            }
            FieldKind::Date => Self::wrap(row.try_get::<Option<NaiveDate>, _>(index)?, Value::Date),
            FieldKind::DateTime => Self::wrap(
                row.try_get::<Option<DateTime<Utc>>, _>(index)?,
                Value::DateTime,
            ),
            FieldKind::Json | FieldKind::Properties => Self::wrap(
                row.try_get::<Option<serde_json::Value>, _>(index)?,
                Value::Json,
            ),
            FieldKind::One2many { .. } | FieldKind::Many2many { .. } => {
                return Err(OrmError::Binding(format!(
                    "`{}` fields have no column",
                    kind.type_name()
                )));
            }
        })
    }

    fn wrap<T>(value: Option<T>, constructor: impl FnOnce(T) -> Value) -> Value {
        value.map(constructor).unwrap_or(Value::Null)
    }
}
