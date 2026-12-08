use crisol_core::{FieldKind, FieldValues, Value};
use crisol_orm::ModelSchema;
use serde_json::{Map, Value as Json};

use crate::ApiError;

/// Reads the `values` of a create or write request into typed values,
/// refusing magic and sensitive fields and computed fields that take no
/// writes (those with an inverse or declared writable do).
pub(crate) struct ValuesReader;

impl ValuesReader {
    pub(crate) fn read(
        schema: &ModelSchema,
        values: &Map<String, Json>,
    ) -> Result<FieldValues, ApiError> {
        let mut typed = FieldValues::new();
        for (field_name, json) in values {
            let field = schema.field(field_name)?;
            if ModelSchema::is_magic(field_name)
                || !field.accepts_writes()
                || field.confidentiality.is_sensitive()
            {
                return Err(ApiError::validation(format!(
                    "`{field_name}` cannot be set through the API"
                )));
            }
            if matches!(field.kind, FieldKind::One2many { .. }) {
                return Err(ApiError::validation(format!(
                    "`{field_name}` lines are edited on their own model"
                )));
            }
            typed.insert(field_name, Value::from_json(&field.kind, json)?);
        }
        Ok(typed)
    }

    /// Reads the values a form holds, for an onchange: every value of a
    /// field the request may send, others (id, lines, secrets) ignored.
    pub(crate) fn read_form(
        schema: &ModelSchema,
        values: &Map<String, Json>,
    ) -> Result<FieldValues, ApiError> {
        let mut typed = FieldValues::new();
        for (field_name, json) in values {
            let Ok(field) = schema.field(field_name) else {
                continue;
            };
            let skipped = ModelSchema::is_magic(field_name)
                || field.confidentiality.is_sensitive()
                || matches!(field.kind, FieldKind::One2many { .. })
                || field.kind.is_binary();
            if !skipped {
                typed.insert(field_name, Value::from_json(&field.kind, json)?);
            }
        }
        Ok(typed)
    }
}
