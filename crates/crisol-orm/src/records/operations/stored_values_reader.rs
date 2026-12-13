use std::collections::HashMap;
use std::sync::Arc;

use crisol_core::{FieldDefinition, FieldKind, FieldValues, Value};
use sqlx::Row;

use crate::access::{AccessRule, RecordGuard};
use crate::sql::TableAlias;
use crate::sql::{RowDecoder, SqlIdentifier, SqlParameters, SqlStatement};
use crate::{Environment, FieldAttachments, ModelSchema, OrmError};

pub(crate) struct StoredValuesReader;

impl StoredValuesReader {
    pub(crate) async fn read_columns(
        environment: &mut Environment,
        schema: &ModelSchema,
        ids: &[i64],
        columns: &[&FieldDefinition],
        guard: Option<&[Arc<AccessRule>]>,
    ) -> Result<HashMap<i64, FieldValues>, OrmError> {
        let mut selected = vec![SqlIdentifier::quote(ModelSchema::ID)?];
        for field in columns {
            selected.push(SqlIdentifier::quote(&field.name)?);
        }
        let mut parameters = SqlParameters::new();
        let checked_rules = match guard {
            Some(rules) => RecordGuard::condition(environment, schema, rules, &mut parameters)?
                .map(|allowed| (rules, allowed)),
            None => None,
        };
        if let Some((_, allowed)) = &checked_rules {
            selected.push(format!("({allowed}) IS NOT FALSE"));
        }
        let placeholder = parameters.push_ids(ids);
        let id_column = SqlIdentifier::quote(ModelSchema::ID)?;
        let sql = format!(
            "SELECT {} FROM {} {alias} WHERE {alias}.{id_column} = ANY({placeholder})",
            selected.join(", "),
            SqlIdentifier::quote(&schema.table)?,
            alias = TableAlias::GUARD
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        if let Some((rules, _)) = checked_rules {
            let denied: Vec<i64> = rows
                .iter()
                .map(|row| {
                    Ok::<_, OrmError>((
                        row.try_get::<i64, _>(0)?,
                        row.try_get::<bool, _>(columns.len() + 1)?,
                    ))
                })
                .collect::<Result<Vec<_>, _>>()?
                .into_iter()
                .filter(|(_, allowed)| !allowed)
                .map(|(id, _)| id)
                .collect();
            if !denied.is_empty() {
                return Err(RecordGuard::refuse(&schema.name, rules, denied));
            }
        }
        let language = environment.context().language();
        let mut records = HashMap::with_capacity(rows.len());
        for row in &rows {
            let id: i64 = row.try_get(0)?;
            let mut record = FieldValues::new().with(ModelSchema::ID, id);
            for (position, field) in columns.iter().enumerate() {
                record.insert(
                    &field.name,
                    RowDecoder::decode_field(row, position + 1, field, language)?,
                );
            }
            records.insert(id, record);
        }
        Ok(records)
    }

    pub(crate) async fn read_contents(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        fields: &[&FieldDefinition],
        records: &mut HashMap<i64, FieldValues>,
    ) -> Result<(), OrmError> {
        if fields.is_empty() {
            return Ok(());
        }
        let mut references = FieldAttachments::read(environment, model, ids, fields).await?;
        for (id, record) in records.iter_mut() {
            for field in fields {
                let value = references
                    .remove(&(*id, field.name.clone()))
                    .map_or(Value::Null, Value::Text);
                record.insert(&field.name, value);
            }
        }
        Ok(())
    }

    pub(crate) async fn read_relation(
        environment: &mut Environment,
        field: &FieldDefinition,
        ids: &[i64],
        records: &mut HashMap<i64, FieldValues>,
    ) -> Result<(), OrmError> {
        let mut parameters = SqlParameters::new();
        let placeholder = parameters.push_ids(ids);
        let sql = match &field.kind {
            FieldKind::One2many { comodel, inverse } => {
                let registry = environment.registry().clone();
                let target = registry.model(comodel)?;
                let inverse = SqlIdentifier::quote(inverse)?;
                let id_column = SqlIdentifier::quote(ModelSchema::ID)?;
                format!(
                    "SELECT {inverse}, {id_column} FROM {} WHERE {inverse} = ANY({placeholder}) ORDER BY {id_column}",
                    SqlIdentifier::quote(&target.table)?
                )
            }
            FieldKind::Many2many {
                relation,
                column,
                comodel_column,
                ..
            } => {
                let column = SqlIdentifier::quote(column)?;
                let comodel_column = SqlIdentifier::quote(comodel_column)?;
                format!(
                    "SELECT {column}, {comodel_column} FROM {} WHERE {column} = ANY({placeholder}) ORDER BY {comodel_column}",
                    SqlIdentifier::quote(relation)?
                )
            }
            _ => return Ok(()),
        };
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        let mut related: HashMap<i64, Vec<i64>> = HashMap::new();
        for row in &rows {
            related
                .entry(row.try_get(0)?)
                .or_default()
                .push(row.try_get(1)?);
        }
        for (id, record) in records.iter_mut() {
            record.insert(
                &field.name,
                Value::Ids(related.remove(id).unwrap_or_default()),
            );
        }
        Ok(())
    }
}
