use crisol_core::{FieldKind, Value};
use sqlx::Row;

use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crate::{Environment, ModelSchema, OrmError};

/// Deletes the old records of transient models (Odoo's `_transient_vacuum`):
/// a transient model's rows live `MAX_AGE_HOURS` after their last write.
/// The ORM vacuums a model each time records of it are created; `vacuum_all`
/// is the cleanup a scheduled job runs.
pub struct TransientVacuum;

impl TransientVacuum {
    /// Odoo's `_transient_max_hours`.
    pub const MAX_AGE_HOURS: i64 = 1;

    /// Vacuums every transient model of the registry; returns the rows deleted.
    pub async fn vacuum_all(environment: &mut Environment) -> Result<usize, OrmError> {
        let registry = environment.registry().clone();
        let mut deleted = 0;
        for schema in registry.models().filter(|schema| schema.transient) {
            deleted += Self::vacuum(environment, schema).await?;
        }
        Ok(deleted)
    }

    /// Deletes the rows of one transient model written before the age limit,
    /// as the superuser, through the ORM (attachments and aggregates follow).
    pub async fn vacuum(
        environment: &mut Environment,
        schema: &ModelSchema,
    ) -> Result<usize, OrmError> {
        let mut parameters = SqlParameters::new();
        let hours =
            parameters.push_value(&FieldKind::Integer, &Value::Integer(Self::MAX_AGE_HOURS))?;
        let rows = environment
            .fetch_all(SqlStatement::new(
                format!(
                    "SELECT \"id\" FROM {} WHERE \"write_date\" < now() - make_interval(hours => {hours}::int)",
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
