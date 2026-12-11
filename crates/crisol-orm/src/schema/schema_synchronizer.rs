use std::collections::{HashMap, HashSet};

use crisol_core::{FieldDefinition, FieldIndex, FieldKind};
use sqlx::Row;

use super::SchemaReport;
use crate::records::ParentPathMaintainer;
use crate::sql::{ColumnType, ConstraintName, SqlIdentifier, SqlStatement, TranslatedText};
use crate::{Environment, ModelSchema, OrmError};

/// Brings the database in line with the registry. It only adds tables,
/// columns, foreign keys and indexes, turns the column of a field that
/// became translatable into `jsonb` (the old text becomes its `en_US`
/// value, like Odoo) and lifts `NOT NULL` from the column of a field that
/// is not required any more; it never drops anything. Destructive changes
/// go in explicit, versioned module migrations.
pub struct SchemaSynchronizer;

impl SchemaSynchronizer {
    /// Needs a role allowed to create extensions, or pg_trgm installed beforehand.
    pub(crate) const TRIGRAM_EXTENSION_SQL: &'static str = "CREATE EXTENSION IF NOT EXISTS pg_trgm";
    pub(crate) const JSONB: &'static str = "jsonb";

    pub async fn synchronize(environment: &mut Environment) -> Result<SchemaReport, OrmError> {
        let registry = environment.registry().clone();
        let mut columns = Self::existing_columns(environment).await?;
        let not_null_columns = Self::not_null_columns(environment).await?;
        let constraints = Self::existing_constraints(environment).await?;
        let mut report = SchemaReport::default();
        for schema in registry.models() {
            let is_new = !columns
                .keys()
                .any(|(existing, _)| existing == &schema.table);
            if is_new {
                Self::create_table(environment, schema, &mut columns, &mut report).await?;
            }
            for field in schema.column_fields() {
                let key = (schema.table.clone(), field.name.clone());
                match columns.get(&key) {
                    Some(column_type) => {
                        let column_type = column_type.clone();
                        let not_null = not_null_columns.contains(&key);
                        Self::update_column(
                            environment,
                            schema,
                            field,
                            &column_type,
                            not_null,
                            &mut report,
                        )
                        .await?;
                    }
                    None => {
                        Self::add_column(environment, schema, field, is_new, &mut report).await?;
                        columns.insert(key, String::new());
                    }
                }
            }
        }
        let mut trigram_ready = false;
        for schema in registry.models() {
            for field in schema.fields() {
                if field.is_related_through_path() || field.is_computed_on_read() {
                    continue;
                }
                Self::ensure_relation(environment, schema, field, &constraints, &mut report)
                    .await?;
                Self::ensure_field_indexes(
                    environment,
                    schema,
                    field,
                    &mut trigram_ready,
                    &mut report,
                )
                .await?;
            }
            if let Some(field_name) = Self::unindexed_order(schema) {
                tracing::debug!(
                    model = %schema.name,
                    field = %field_name,
                    "the default order of the model starts with a column without a btree index"
                );
                report
                    .unindexed_orders
                    .push(format!("{}.{field_name}", schema.name));
            }
        }
        for schema in registry.models() {
            Self::ensure_table_constraints(environment, schema, &constraints, &mut report).await?;
        }
        Ok(report)
    }

    /// Creates the table of a model with its magic columns.
    async fn create_table(
        environment: &mut Environment,
        schema: &ModelSchema,
        columns: &mut HashMap<(String, String), String>,
        report: &mut SchemaReport,
    ) -> Result<(), OrmError> {
        let table = SqlIdentifier::quote(&schema.table)?;
        environment
            .execute(SqlStatement::without_parameters(Self::create_table_sql(
                &table,
            )))
            .await?;
        for magic in [
            ModelSchema::ID,
            ModelSchema::CREATE_DATE,
            ModelSchema::WRITE_DATE,
            ModelSchema::CREATE_UID,
            ModelSchema::WRITE_UID,
        ] {
            columns.insert((schema.table.clone(), magic.to_owned()), String::new());
        }
        report.tables_created.push(schema.table.clone());
        Ok(())
    }

    /// Turns the column of a field that became translatable into `jsonb`
    /// and lifts `NOT NULL` from a field that is not required any more.
    async fn update_column(
        environment: &mut Environment,
        schema: &ModelSchema,
        field: &FieldDefinition,
        column_type: &str,
        not_null: bool,
        report: &mut SchemaReport,
    ) -> Result<(), OrmError> {
        let table = SqlIdentifier::quote(&schema.table)?;
        if field.translation.is_translated() && column_type != Self::JSONB {
            environment
                .execute(SqlStatement::without_parameters(
                    Self::translatable_column_sql(&table, &field.name)?,
                ))
                .await?;
            report
                .columns_translated
                .push(format!("{}.{}", schema.table, field.name));
        }
        if not_null && !ModelSchema::is_magic(&field.name) && !Self::needs_not_null(field) {
            environment
                .execute(SqlStatement::without_parameters(format!(
                    "ALTER TABLE {table} ALTER COLUMN {} DROP NOT NULL",
                    SqlIdentifier::quote(&field.name)?
                )))
                .await?;
            report
                .columns_made_optional
                .push(format!("{}.{}", schema.table, field.name));
        }
        Ok(())
    }

    /// Adds the column of a field; a new `parent_path` of an existing table
    /// is filled at once.
    async fn add_column(
        environment: &mut Environment,
        schema: &ModelSchema,
        field: &FieldDefinition,
        table_is_new: bool,
        report: &mut SchemaReport,
    ) -> Result<(), OrmError> {
        let table = SqlIdentifier::quote(&schema.table)?;
        environment
            .execute(SqlStatement::without_parameters(Self::add_column_sql(
                &table,
                field,
                table_is_new,
            )?))
            .await?;
        if !table_is_new && field.name == ModelSchema::PARENT_PATH {
            ParentPathMaintainer::rebuild(environment, schema).await?;
        }
        report
            .columns_added
            .push(format!("{}.{}", schema.table, field.name));
        Ok(())
    }

    /// The foreign key of a many2one, or the table of a many2many with its index.
    async fn ensure_relation(
        environment: &mut Environment,
        schema: &ModelSchema,
        field: &FieldDefinition,
        constraints: &HashSet<String>,
        report: &mut SchemaReport,
    ) -> Result<(), OrmError> {
        let registry = environment.registry().clone();
        match &field.kind {
            FieldKind::Many2one { comodel, on_delete } => {
                let name = ConstraintName::of(
                    &schema.table,
                    &field.name,
                    ConstraintName::FOREIGN_KEY_SUFFIX,
                );
                if constraints.contains(&name) {
                    return Ok(());
                }
                let target = registry.model(comodel)?;
                let sql = format!(
                    "ALTER TABLE {} ADD CONSTRAINT {} FOREIGN KEY ({}) REFERENCES {} (\"id\") ON DELETE {}",
                    SqlIdentifier::quote(&schema.table)?,
                    SqlIdentifier::quote(&name)?,
                    SqlIdentifier::quote(&field.name)?,
                    SqlIdentifier::quote(&target.table)?,
                    on_delete.sql()
                );
                environment
                    .execute(SqlStatement::without_parameters(sql))
                    .await?;
                report.foreign_keys_added += 1;
            }
            FieldKind::Many2many {
                comodel,
                relation,
                column,
                comodel_column,
            } => {
                let target = registry.model(comodel)?;
                environment
                    .execute(SqlStatement::without_parameters(Self::relation_table_sql(
                        schema,
                        target,
                        relation,
                        column,
                        comodel_column,
                    )?))
                    .await?;
                environment
                    .execute(SqlStatement::without_parameters(Self::index_sql(
                        relation,
                        comodel_column,
                    )?))
                    .await?;
                report.indexes_ensured += 1;
            }
            _ => {}
        }
        Ok(())
    }

    /// The btree and trigram indexes a stored, untranslated field asks for;
    /// `pg_trgm` is created before the first trigram index.
    async fn ensure_field_indexes(
        environment: &mut Environment,
        schema: &ModelSchema,
        field: &FieldDefinition,
        trigram_ready: &mut bool,
        report: &mut SchemaReport,
    ) -> Result<(), OrmError> {
        if !field.has_column()
            || field.translation.is_translated()
            || field.index == FieldIndex::None
        {
            return Ok(());
        }
        if field.index.has_trigram() && !*trigram_ready {
            let sql = Self::TRIGRAM_EXTENSION_SQL.to_owned();
            environment
                .execute(SqlStatement::without_parameters(sql))
                .await?;
            *trigram_ready = true;
        }
        for sql in Self::field_index_sql(&schema.table, field)? {
            environment
                .execute(SqlStatement::without_parameters(sql))
                .await?;
            report.indexes_ensured += 1;
        }
        Ok(())
    }

    /// The unique indexes and the SQL checks a model declares.
    async fn ensure_table_constraints(
        environment: &mut Environment,
        schema: &ModelSchema,
        constraints: &HashSet<String>,
        report: &mut SchemaReport,
    ) -> Result<(), OrmError> {
        for columns in &schema.unique_constraints {
            let sql = Self::unique_index_sql(&schema.table, columns)?;
            environment
                .execute(SqlStatement::without_parameters(sql))
                .await?;
            report.indexes_ensured += 1;
        }
        for check in &schema.checks {
            let name = ConstraintName::of(&schema.table, &check.name, ConstraintName::CHECK_SUFFIX);
            if constraints.contains(&name) {
                continue;
            }
            let sql = format!(
                "ALTER TABLE {} ADD CONSTRAINT {} CHECK ({})",
                SqlIdentifier::quote(&schema.table)?,
                SqlIdentifier::quote(&name)?,
                check.expression
            );
            environment
                .execute(SqlStatement::without_parameters(sql))
                .await?;
            report.checks_added += 1;
        }
        Ok(())
    }

    fn create_table_sql(table: &str) -> String {
        format!(
            "CREATE TABLE {table} (\
             \"id\" bigint GENERATED BY DEFAULT AS IDENTITY PRIMARY KEY, \
             \"create_date\" timestamp with time zone NOT NULL DEFAULT now(), \
             \"write_date\" timestamp with time zone NOT NULL DEFAULT now(), \
             \"create_uid\" bigint, \
             \"write_uid\" bigint)"
        )
    }

    /// NOT NULL is only set on new tables: existing rows may lack a value.
    fn add_column_sql(
        table: &str,
        field: &FieldDefinition,
        is_new_table: bool,
    ) -> Result<String, OrmError> {
        let column_type = ColumnType::of_field(field).unwrap_or("text");
        let not_null = if is_new_table && Self::needs_not_null(field) {
            " NOT NULL"
        } else {
            ""
        };
        Ok(format!(
            "ALTER TABLE {table} ADD COLUMN {} {column_type}{not_null}",
            SqlIdentifier::quote(&field.name)?
        ))
    }

    /// Whether the field's column is `NOT NULL`: required, and given by
    /// whoever writes the record rather than computed or related.
    fn needs_not_null(field: &FieldDefinition) -> bool {
        field.required && !field.is_computed() && field.related.is_none()
    }

    /// `{"en_US": <old text>}`, keeping empty values empty.
    fn translatable_column_sql(table: &str, column: &str) -> Result<String, OrmError> {
        let column = SqlIdentifier::quote(column)?;
        Ok(format!(
            "ALTER TABLE {table} ALTER COLUMN {column} TYPE jsonb USING \
             CASE WHEN {column} IS NULL THEN NULL \
             ELSE jsonb_build_object('{}', {column}::text) END",
            TranslatedText::SOURCE_LANGUAGE
        ))
    }

    fn relation_table_sql(
        schema: &ModelSchema,
        target: &ModelSchema,
        relation: &str,
        column: &str,
        comodel_column: &str,
    ) -> Result<String, OrmError> {
        let column = SqlIdentifier::quote(column)?;
        let comodel_column = SqlIdentifier::quote(comodel_column)?;
        Ok(format!(
            "CREATE TABLE IF NOT EXISTS {} (\
             {column} bigint NOT NULL REFERENCES {} (\"id\") ON DELETE CASCADE, \
             {comodel_column} bigint NOT NULL REFERENCES {} (\"id\") ON DELETE CASCADE, \
             PRIMARY KEY ({column}, {comodel_column}))",
            SqlIdentifier::quote(relation)?,
            SqlIdentifier::quote(&schema.table)?,
            SqlIdentifier::quote(&target.table)?
        ))
    }

    /// The first column of the model's default order when no btree index
    /// starts with it (`id` has its primary key, unique constraints their
    /// index): every list would sort the whole table.
    fn unindexed_order(schema: &ModelSchema) -> Option<&str> {
        let first = schema.order.split(',').next()?.split_whitespace().next()?;
        let field = schema.field(first).ok()?;
        let unique = schema
            .unique_constraints
            .iter()
            .any(|columns| columns.first() == Some(&field.name));
        (field.has_column()
            && field.name != ModelSchema::ID
            && !field.translation.is_translated()
            && !field.index.has_btree()
            && !unique)
            .then_some(field.name.as_str())
    }

    /// The indexes of a field: one, or a btree and a trigram index.
    fn field_index_sql(table: &str, field: &FieldDefinition) -> Result<Vec<String>, OrmError> {
        match field.index {
            FieldIndex::Prefix => Ok(vec![Self::prefix_index_sql(table, &field.name)?]),
            FieldIndex::Trigram => Ok(vec![Self::trigram_index_sql(table, &field.name)?]),
            FieldIndex::BtreeAndTrigram => Ok(vec![
                Self::index_sql(table, &field.name)?,
                Self::trigram_index_sql(table, &field.name)?,
            ]),
            FieldIndex::Btree | FieldIndex::None => Ok(vec![Self::index_sql(table, &field.name)?]),
        }
    }

    fn prefix_index_sql(table: &str, column: &str) -> Result<String, OrmError> {
        Ok(format!(
            "CREATE INDEX IF NOT EXISTS {} ON {} ({} text_pattern_ops)",
            SqlIdentifier::quote(&ConstraintName::of(
                table,
                column,
                ConstraintName::PREFIX_SUFFIX
            ))?,
            SqlIdentifier::quote(table)?,
            SqlIdentifier::quote(column)?
        ))
    }

    fn trigram_index_sql(table: &str, column: &str) -> Result<String, OrmError> {
        Ok(format!(
            "CREATE INDEX IF NOT EXISTS {} ON {} USING gin ({} gin_trgm_ops)",
            SqlIdentifier::quote(&ConstraintName::of(
                table,
                column,
                ConstraintName::TRIGRAM_SUFFIX
            ))?,
            SqlIdentifier::quote(table)?,
            SqlIdentifier::quote(column)?
        ))
    }

    fn unique_index_sql(table: &str, columns: &[String]) -> Result<String, OrmError> {
        let quoted = columns
            .iter()
            .map(|column| SqlIdentifier::quote(column))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(format!(
            "CREATE UNIQUE INDEX IF NOT EXISTS {} ON {} ({})",
            SqlIdentifier::quote(&ConstraintName::of(
                table,
                &columns.join("_"),
                ConstraintName::UNIQUE_SUFFIX
            ))?,
            SqlIdentifier::quote(table)?,
            quoted.join(", ")
        ))
    }

    fn index_sql(table: &str, column: &str) -> Result<String, OrmError> {
        Ok(format!(
            "CREATE INDEX IF NOT EXISTS {} ON {} ({})",
            SqlIdentifier::quote(&ConstraintName::of(
                table,
                column,
                ConstraintName::INDEX_SUFFIX
            ))?,
            SqlIdentifier::quote(table)?,
            SqlIdentifier::quote(column)?
        ))
    }

    /// `(table, column)` → data type.
    async fn existing_columns(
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

    /// `(table, column)` of the columns declared `NOT NULL`.
    async fn not_null_columns(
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

    /// Names of the foreign keys and checks already in the schema.
    async fn existing_constraints(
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
