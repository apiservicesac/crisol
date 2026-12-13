use crisol_core::{CrisolError, Value};
use sqlx::Row;

use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crate::{Environment, ModelSchema, OrmError};

pub(crate) struct ParentPathMaintainer;

impl ParentPathMaintainer {
    pub(crate) const SEPARATOR: char = '/';

    pub(crate) async fn after_create(
        environment: &mut Environment,
        schema: &ModelSchema,
        ids: &[i64],
    ) -> Result<(), OrmError> {
        let Some(parent_name) = &schema.parent_store else {
            return Ok(());
        };
        if ids.is_empty() {
            return Ok(());
        }
        let table = SqlIdentifier::quote(&schema.table)?;
        let path = SqlIdentifier::quote(ModelSchema::PARENT_PATH)?;
        let parent = SqlIdentifier::quote(parent_name)?;
        let mut parameters = SqlParameters::new();
        let placeholder = parameters.push_ids(ids);
        let id_column = SqlIdentifier::quote(ModelSchema::ID)?;
        let sql = format!(
            "UPDATE {table} c SET {path} = COALESCE((SELECT p.{path} FROM {table} p WHERE p.{id_column} = c.{parent}), '') \
             || c.{id_column}::text || '/' WHERE c.{id_column} = ANY({placeholder})"
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }

    pub(crate) async fn check_move(
        environment: &mut Environment,
        schema: &ModelSchema,
        ids: &[i64],
        new_parent: &Value,
    ) -> Result<(), OrmError> {
        let Value::Integer(parent_id) = new_parent else {
            return Ok(());
        };
        let cycle = || {
            OrmError::from(CrisolError::Validation(format!(
                "`{}` records cannot be their own ancestors",
                schema.name
            )))
        };
        if ids.contains(parent_id) {
            return Err(cycle());
        }
        let mut parameters = SqlParameters::new();
        let placeholder = parameters.push_ids(&[*parent_id]);
        let id_column = SqlIdentifier::quote(ModelSchema::ID)?;
        let sql = format!(
            "SELECT {} FROM {} WHERE {id_column} = ANY({placeholder})",
            SqlIdentifier::quote(ModelSchema::PARENT_PATH)?,
            SqlIdentifier::quote(&schema.table)?
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let ancestors = match rows.first() {
            Some(row) => Self::ids_of(&row.try_get::<Option<String>, _>(0)?.unwrap_or_default()),
            None => Vec::new(),
        };
        if ancestors.iter().any(|ancestor| ids.contains(ancestor)) {
            return Err(cycle());
        }
        Ok(())
    }

    pub(crate) async fn after_move(
        environment: &mut Environment,
        schema: &ModelSchema,
        ids: &[i64],
    ) -> Result<(), OrmError> {
        let Some(parent_name) = &schema.parent_store else {
            return Ok(());
        };
        let table = SqlIdentifier::quote(&schema.table)?;
        let path = SqlIdentifier::quote(ModelSchema::PARENT_PATH)?;
        let parent = SqlIdentifier::quote(parent_name)?;
        let mut parameters = SqlParameters::new();
        let placeholder = parameters.push_ids(ids);
        let id_column = SqlIdentifier::quote(ModelSchema::ID)?;
        let sql = format!(
            "WITH moved AS (\
               SELECT c.{id_column}, c.{path} AS old_path, \
                      COALESCE(p.{path}, '') || c.{id_column}::text || '/' AS new_path \
               FROM {table} c LEFT JOIN {table} p ON p.{id_column} = c.{parent} \
               WHERE c.{id_column} = ANY({placeholder})), \
             targets AS (\
               SELECT DISTINCT ON (d.{id_column}) d.{id_column}, \
                      m.new_path || substr(d.{path}, length(m.old_path) + 1) AS new_path \
               FROM moved m JOIN {table} d ON d.{path} LIKE m.old_path || '%' \
               ORDER BY d.{id_column}, length(m.old_path) DESC) \
             UPDATE {table} t SET {path} = targets.new_path FROM targets \
             WHERE t.{id_column} = targets.{id_column} AND t.{path} IS DISTINCT FROM targets.new_path"
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }

    pub(crate) async fn rebuild(
        environment: &mut Environment,
        schema: &ModelSchema,
    ) -> Result<(), OrmError> {
        let Some(parent_name) = &schema.parent_store else {
            return Ok(());
        };
        let table = SqlIdentifier::quote(&schema.table)?;
        let path = SqlIdentifier::quote(ModelSchema::PARENT_PATH)?;
        let parent = SqlIdentifier::quote(parent_name)?;
        let id_column = SqlIdentifier::quote(ModelSchema::ID)?;
        let sql = format!(
            "WITH RECURSIVE tree AS (\
               SELECT {id_column}, {id_column}::text || '/' AS new_path FROM {table} WHERE {parent} IS NULL \
               UNION ALL \
               SELECT c.{id_column}, tree.new_path || c.{id_column}::text || '/' \
               FROM {table} c JOIN tree ON c.{parent} = tree.{id_column}) \
             UPDATE {table} t SET {path} = tree.new_path FROM tree WHERE t.{id_column} = tree.{id_column}"
        );
        environment
            .execute(SqlStatement::without_parameters(sql))
            .await?;
        Ok(())
    }

    pub(crate) fn ids_of(path: &str) -> Vec<i64> {
        path.split(Self::SEPARATOR)
            .filter_map(|segment| segment.parse().ok())
            .collect()
    }
}
