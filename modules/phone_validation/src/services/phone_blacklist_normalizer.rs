use crisol_core::{BoxFuture, FieldValues, Value};
use crisol_orm::{Environment, ModelSchema, OrmError, RecordObserver};

use super::PhoneBlacklistEntries;
use crate::models::PhoneBlacklist;

pub struct PhoneBlacklistNormalizer;

impl PhoneBlacklistNormalizer {
    const NUMBER_FIELD: &'static str = "number";

    async fn normalize(environment: &mut Environment, ids: Vec<i64>) -> Result<(), OrmError> {
        let rows = environment
            .as_superuser(async |environment| {
                environment
                    .browse(PhoneBlacklist::NAME, ids)
                    .read(environment, &[Self::NUMBER_FIELD])
                    .await
            })
            .await?;
        for row in rows {
            let Some(number) = row
                .get(Self::NUMBER_FIELD)
                .and_then(Value::as_text)
                .map(str::to_owned)
            else {
                continue;
            };
            let Some(sanitized) = PhoneBlacklistEntries::sanitized(environment, &number).await?
            else {
                return Err(environment.user_error(PhoneBlacklistEntries::INVALID));
            };
            if sanitized == number {
                continue;
            }
            let id = row
                .get(ModelSchema::ID)
                .and_then(Value::as_integer)
                .unwrap_or_default();
            environment
                .as_superuser(async |environment| {
                    environment
                        .browse(PhoneBlacklist::NAME, vec![id])
                        .write(
                            environment,
                            FieldValues::new().with(Self::NUMBER_FIELD, sanitized.as_str()),
                        )
                        .await
                })
                .await?;
        }
        Ok(())
    }
}

impl RecordObserver for PhoneBlacklistNormalizer {
    fn observes(&self, schema: &ModelSchema) -> bool {
        schema.name() == PhoneBlacklist::NAME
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
            if !values.contains(Self::NUMBER_FIELD) {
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
