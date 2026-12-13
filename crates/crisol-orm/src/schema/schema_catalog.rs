use std::collections::{HashMap, HashSet};

use sqlx::Row;

use crate::sql::SqlStatement;
use crate::{Environment, OrmError};

pub(crate) struct SchemaCatalog;

impl SchemaCatalog {
    pub(crate) async fn existing_columns(
        environment: &mut Environment,
    ) -> Result<HashMap<(String, String), String>, OrmError> {
        let rows = environment
            .fetch_all(SqlStatement::without_parameters(
                "SELECT table_name::text, column_name::text, data_type::text FROM information_schema.columns WHERE table_schema = current_schema()".to_owned(),
            ))
            .await?;
        rows.iter()
            .map(|row| {
                Ok((
                    (row.try_get::<String, _>(0)?, row.try_get::<String, _>(1)?),
                    row.try_get::<String, _>(2)?,
                ))
            })
            .collect()
    }

    pub(crate) async fn not_null_columns(
        environment: &mut Environment,
    ) -> Result<HashSet<(String, String)>, OrmError> {
        let rows = environment
            .fetch_all(SqlStatement::without_parameters(
                "SELECT table_name::text, column_name::text FROM information_schema.columns WHERE table_schema = current_schema() AND is_nullable = 'NO'".to_owned(),
            ))
            .await?;
        rows.iter()
            .map(|row| Ok((row.try_get::<String, _>(0)?, row.try_get::<String, _>(1)?)))
            .collect()
    }

    pub(crate) async fn existing_constraints(
        environment: &mut Environment,
    ) -> Result<HashSet<String>, OrmError> {
        let rows = environment
            .fetch_all(SqlStatement::without_parameters(
                "SELECT conname::text FROM pg_constraint WHERE contype IN ('f', 'c') AND connamespace = current_schema()::regnamespace".to_owned(),
            ))
            .await?;
        rows.iter()
            .map(|row| Ok(row.try_get::<String, _>(0)?))
            .collect()
    }
}
