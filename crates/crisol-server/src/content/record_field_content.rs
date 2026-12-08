use crisol_core::{FieldDefinition, FieldValues, Value};
use crisol_orm::ModelSchema;

use crate::ApiError;
use crate::request_scope::RequestScope;

/// The content reference of a binary or image field of one record, read
/// with the user's permissions (enforced by the ORM), plus a few other
/// fields of the record.
pub(crate) struct RecordFieldContent {
    pub reference: Option<String>,
    pub values: FieldValues,
}

impl RecordFieldContent {
    /// The binary field `field_name` of the model, unless it is sensitive.
    pub(crate) fn field<'a>(
        schema: &'a ModelSchema,
        field_name: &str,
    ) -> Result<&'a FieldDefinition, ApiError> {
        let field = schema.field(field_name)?;
        if !field.kind.is_binary() || field.confidentiality.is_sensitive() {
            return Err(ApiError::not_found(format!(
                "`{}.{field_name}` has no content to serve",
                schema.name
            )));
        }
        Ok(field)
    }

    pub(crate) async fn read(
        scope: &mut RequestScope,
        schema: &ModelSchema,
        id: i64,
        field: &FieldDefinition,
        other_fields: &[&str],
    ) -> Result<Self, ApiError> {
        let mut fields = vec![field.name.as_str()];
        for other in other_fields {
            let readable = schema
                .field(other)
                .is_ok_and(|candidate| !candidate.confidentiality.is_sensitive());
            if !readable {
                return Err(ApiError::bad_request(format!(
                    "`{}.{other}` cannot be read",
                    schema.name
                )));
            }
            fields.push(other);
        }
        let values = scope
            .environment
            .browse(&schema.name, vec![id])
            .read(&mut scope.environment, &fields)
            .await?
            .pop()
            .ok_or_else(|| ApiError::not_found(format!("{} {id} does not exist", schema.name)))?;
        let reference = values
            .get(&field.name)
            .and_then(Value::as_text)
            .map(str::to_owned);
        Ok(Self { reference, values })
    }
}
