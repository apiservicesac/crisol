use crisol_core::{BoxFuture, FieldValues, Value};
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver};

use super::AdditionalIdentifiers;
use crate::models::Partner;

pub struct AdditionalIdentifiersCheck;

impl AdditionalIdentifiersCheck {
    const FIELD: &'static str = "additional_identifiers";

    fn check(environment: &Environment, values: &FieldValues) -> Result<(), OrmError> {
        let identifiers = match values.get(Self::FIELD) {
            Some(Value::Json(json)) => Some(json),
            _ => None,
        };
        AdditionalIdentifiers::validate(identifiers)
            .map_err(|message| environment.user_error(message))
    }
}

impl RecordObserver for AdditionalIdentifiersCheck {
    fn observes(&self, schema: &ModelSchema) -> bool {
        schema.name() == Partner::NAME
    }

    fn previous_fields(&self, _schema: &ModelSchema) -> Vec<String> {
        Vec::new()
    }

    fn created<'a>(
        &'a self,
        environment: &'a mut Environment,
        _model: &'a str,
        _ids: &'a [i64],
        values: &'a [FieldValues],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            for record in values {
                Self::check(environment, record)?;
            }
            Ok(())
        })
    }

    fn written<'a>(
        &'a self,
        environment: &'a mut Environment,
        _model: &'a str,
        _previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move { Self::check(environment, values) })
    }

    fn unlinking<'a>(
        &'a self,
        _environment: &'a mut Environment,
        _model: &'a str,
        _ids: &'a [i64],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async { Ok(()) })
    }
}
