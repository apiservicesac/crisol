use crisol_core::{CrisolError, FieldKind, FieldValues, Value};

use crate::ModelSchema;

/// Checks values before they reach SQL: known fields, no writes to computed
/// or magic fields, allowed selection options and required values.
pub(crate) struct ValuesValidator;

impl ValuesValidator {
    pub(crate) fn check_writable(
        schema: &ModelSchema,
        values: &FieldValues,
    ) -> Result<(), CrisolError> {
        for (field_name, value) in values.iter() {
            let field = schema.field(field_name)?;
            let is_maintained_path =
                schema.parent_store.is_some() && field_name == ModelSchema::PARENT_PATH;
            if ModelSchema::is_magic(field_name) || is_maintained_path {
                return Err(CrisolError::Validation(format!(
                    "`{}.{field_name}` is maintained by the server and cannot be written",
                    schema.name
                )));
            }
            if !field.accepts_writes() {
                return Err(CrisolError::Validation(format!(
                    "`{}.{field_name}` is computed and cannot be written",
                    schema.name
                )));
            }
            if field.required && value.is_null() {
                return Err(CrisolError::Validation(format!(
                    "`{}.{field_name}` is required",
                    schema.name
                )));
            }
            if field.kind == FieldKind::Properties
                && !matches!(
                    value,
                    Value::Null | Value::Json(serde_json::Value::Object(_))
                )
            {
                return Err(CrisolError::Validation(format!(
                    "`{}.{field_name}` takes a JSON object",
                    schema.name
                )));
            }
            if let (FieldKind::Selection(options), Value::Text(text)) = (&field.kind, value)
                && field.selection_method.is_none()
                && !options.iter().any(|option| &option.value == text)
            {
                return Err(CrisolError::Validation(format!(
                    "`{text}` is not an option of `{}.{field_name}`",
                    schema.name
                )));
            }
        }
        Ok(())
    }

    pub(crate) fn check_required(
        schema: &ModelSchema,
        values: &FieldValues,
    ) -> Result<(), CrisolError> {
        let missing = schema
            .column_fields()
            .filter(|field| field.required && !field.is_computed() && field.related.is_none())
            .find(|field| values.get(&field.name).is_none_or(Value::is_null));
        match missing {
            Some(field) => Err(CrisolError::Validation(format!(
                "`{}.{}` is required",
                schema.name, field.name
            ))),
            None => Ok(()),
        }
    }
}
