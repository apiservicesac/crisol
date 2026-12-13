use crisol_core::{CrisolError, FieldKind, FieldValues, UserMessage, Value};

use crate::{Environment, ModelSchema, OrmError, OrmMessages};

pub(crate) struct ValuesValidator;

impl ValuesValidator {
    pub(crate) fn check_writable(
        environment: &Environment,
        schema: &ModelSchema,
        values: &FieldValues,
    ) -> Result<(), OrmError> {
        for (field_name, value) in values.iter() {
            let field = schema.field(field_name)?;
            let is_maintained_path =
                schema.parent_store.is_some() && field_name == ModelSchema::PARENT_PATH;
            if ModelSchema::is_magic(field_name) || is_maintained_path {
                return Err(CrisolError::Validation(format!(
                    "`{}.{field_name}` is maintained by the server and cannot be written",
                    schema.name
                ))
                .into());
            }
            if !field.accepts_writes() {
                return Err(CrisolError::Validation(format!(
                    "`{}.{field_name}` is computed and cannot be written",
                    schema.name
                ))
                .into());
            }
            if field.required && value.is_null() {
                return Err(environment
                    .user_error(UserMessage::new(OrmMessages::REQUIRED).argument(&field.string)));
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
                ))
                .into());
            }
            if let (FieldKind::Selection(options), Value::Text(text)) = (&field.kind, value)
                && field.selection_method.is_none()
                && !options.iter().any(|option| &option.value == text)
            {
                return Err(environment.user_error(
                    UserMessage::new(OrmMessages::NOT_AN_OPTION)
                        .argument(text)
                        .argument(&field.string),
                ));
            }
        }
        Ok(())
    }

    pub(crate) fn check_required(
        environment: &Environment,
        schema: &ModelSchema,
        values: &FieldValues,
    ) -> Result<(), OrmError> {
        let missing = schema
            .column_fields()
            .filter(|field| field.required && !field.is_computed() && field.related.is_none())
            .find(|field| values.get(&field.name).is_none_or(Value::is_null));
        match missing {
            Some(field) => Err(environment
                .user_error(UserMessage::new(OrmMessages::REQUIRED).argument(&field.string))),
            None => Ok(()),
        }
    }
}
