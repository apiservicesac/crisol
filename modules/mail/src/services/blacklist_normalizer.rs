use crisol_core::{BoxFuture, FieldValues, Value};
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver};

use super::EmailNormalizer;
use crate::models::Blacklist;

pub struct BlacklistNormalizer;

impl BlacklistNormalizer {
    const EMAIL_FIELD: &'static str = "email";

    async fn normalize(environment: &mut Environment, ids: Vec<i64>) -> Result<(), OrmError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(Blacklist::NAME, ids)
                    .read(environment, &[Self::EMAIL_FIELD])
                    .await
            })
            .await?;
        for row in rows {
            let Some(email) = row.get(Self::EMAIL_FIELD).and_then(Value::as_text) else {
                continue;
            };
            let Some(normalized) =
                EmailNormalizer::normalize(email).filter(|normalized| normalized != email)
            else {
                continue;
            };
            let id = row
                .get(ModelSchema::ID)
                .and_then(Value::as_integer)
                .unwrap_or_default();
            environment
                .as_superuser(async |environment| {
                    environment
                        .browse(Blacklist::NAME, vec![id])
                        .write(
                            environment,
                            FieldValues::new().with(Self::EMAIL_FIELD, normalized.as_str()),
                        )
                        .await
                })
                .await?;
        }
        Ok(())
    }
}

impl RecordObserver for BlacklistNormalizer {
    fn observes(&self, schema: &ModelSchema) -> bool {
        schema.name() == Blacklist::NAME
    }

    fn previous_fields(&self, _schema: &ModelSchema) -> Vec<String> {
        Vec::new()
    }

    fn created<'a>(
        &'a self,
        environment: &'a mut Environment,
        _model: &'a str,
        ids: &'a [i64],
        _values: &'a [FieldValues],
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::normalize(environment, ids.to_vec()))
    }

    fn written<'a>(
        &'a self,
        environment: &'a mut Environment,
        _model: &'a str,
        previous: &'a [FieldValues],
        values: &'a FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(async move {
            if !values.contains(Self::EMAIL_FIELD) {
                return Ok(());
            }
            let ids = previous
                .iter()
                .filter_map(|row| row.get(ModelSchema::ID).and_then(Value::as_integer))
                .collect();
            Self::normalize(environment, ids).await
        })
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
