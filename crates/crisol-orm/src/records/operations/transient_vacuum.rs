use crisol_core::{FieldKind, Value};
use sqlx::Row;

use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crate::{Environment, ModelSchema, OrmError};

pub struct TransientVacuum;

impl TransientVacuum {
    pub const MAX_AGE_HOURS: i64 = 1;

    pub async fn vacuum_all(environment: &mut Environment) -> Result<usize, OrmError> {
        let registry = environment.registry().clone();
        let mut deleted = 0;
        for schema in registry.models().filter(|schema| schema.transient) {
            deleted += Self::vacuum(environment, schema).await?;
        }
        Ok(deleted)
    }

    pub async fn vacuum(
        environment: &mut Environment,
        schema: &ModelSchema,
    ) -> Result<usize, OrmError> {
        let mut parameters = SqlParameters::new();
        let hours =
            parameters.push_value(&FieldKind::Integer, &Value::Integer(Self::MAX_AGE_HOURS))?;
        let [id_column, write_date_column] =
            SqlIdentifier::quote_all([ModelSchema::ID, ModelSchema::WRITE_DATE])?;
        let rows = environment
            .fetch_all(SqlStatement::new(
                format!(
                    "SELECT {id_column} FROM {} WHERE {write_date_column} < now() - make_interval(hours => {hours}::int)",
                    SqlIdentifier::quote(&schema.table)?
                ),
                parameters,
            ))
            .await?;
        let ids = rows
            .iter()
            .map(|row| row.try_get::<i64, _>(0))
            .collect::<Result<Vec<_>, _>>()?;
        if ids.is_empty() {
            return Ok(0);
        }
        let deleted = environment
            .as_superuser(async |environment| {
                environment
                    .browse(&schema.name, ids.clone())
                    .unlink(environment)
                    .await
            })
            .await;
        deleted?;
        Ok(ids.len())
    }
}
