use std::collections::BTreeSet;

use crisol_core::{BoxFuture, FieldDefinition, FieldKind, FieldValues, Value};
use sqlx::Row;

use super::{CreatePreparation, CreatedRelations, PreparedRows};
use crate::access::{NestedWriteGuard, Operation, RecordGuard};
use crate::records::{
    ChangePropagator, ConstraintChecker, DefaultResolver, ParentPathMaintainer, TransientVacuum,
    ValuesNormalizer, ValuesValidator,
};
use crate::sql::{ColumnValues, SqlIdentifier, SqlParameters, SqlStatement, TranslatedText};
use crate::{Environment, ModelSchema, OrmError};

pub(crate) struct CreateExecutor;

impl CreateExecutor {
    pub(crate) const BATCH_SIZE: usize = 10_000;

    pub(crate) fn create<'a>(
        environment: &'a mut Environment,
        model: &'a str,
        rows: Vec<FieldValues>,
    ) -> BoxFuture<'a, Result<Vec<i64>, OrmError>> {
        Box::pin(async move {
            if rows.is_empty() {
                return Ok(Vec::new());
            }
            let rules = RecordGuard::rules(environment, model, &[Operation::Create]).await?;
            if let Some(field_access) = environment.field_access(model).await? {
                for row in &rows {
                    field_access.ensure_writable(row)?;
                }
            }
            for row in &rows {
                NestedWriteGuard::check(environment, model, row).await?;
            }
            let registry = environment.registry().clone();
            let observers = registry.record_observers(model)?;
            let values = if observers.is_empty() {
                Vec::new()
            } else {
                rows.clone()
            };
            let created = environment
                .as_superuser(async |environment| {
                    Self::create_unguarded(environment, model, rows).await
                })
                .await;
            let ids = created?;
            RecordGuard::ensure_after(environment, model, &ids, &rules).await?;
            environment.records_changed(model).await?;
            for observer in observers {
                observer.created(environment, model, &ids, &values).await?;
            }
            let schema = registry.model(model)?;
            if schema.transient {
                TransientVacuum::vacuum(environment, schema).await?;
            }
            Ok(ids)
        })
    }

    fn create_unguarded<'a>(
        environment: &'a mut Environment,
        model: &'a str,
        rows: Vec<FieldValues>,
    ) -> BoxFuture<'a, Result<Vec<i64>, OrmError>> {
        Box::pin(async move {
            let registry = environment.registry().clone();
            let schema = registry.model(model)?;
            let defaults = DefaultResolver::prepare(environment, model).await?;
            let mut normalizer = ValuesNormalizer::new();
            let (mut normalized, mut forwarded) =
                CreatePreparation::normalize(environment, schema, rows, &mut normalizer).await?;
            CreatedRelations::create_parents(environment, schema, &mut normalized, &mut forwarded)
                .await?;
            let path_inputs =
                CreatePreparation::path_inputs(environment, schema, &normalized).await?;
            let PreparedRows {
                rows: mut prepared,
                relational,
                given,
            } = CreatePreparation::prepare_all(schema, &defaults, normalized)?;
            let mut prepared_fields =
                CreatePreparation::fill_related(environment, schema, &mut prepared, &given).await?;
            if CreatePreparation::allocate_ids(environment, schema, &mut prepared).await? {
                prepared_fields.insert(ModelSchema::ID.to_owned());
            }
            CreatePreparation::compute_missing(
                environment,
                schema,
                &mut prepared,
                &given,
                path_inputs,
            )
            .await?;
            for row in &prepared {
                ValuesValidator::check_required(environment, schema, row)?;
            }
            let mut ids = Vec::with_capacity(prepared.len());
            for batch in prepared.chunks(Self::BATCH_SIZE) {
                let inserted = Self::insert(environment, schema, batch).await?;
                ParentPathMaintainer::after_create(environment, schema, &inserted).await?;
                ids.extend(inserted);
            }
            CreatedRelations::write_linked(environment, schema, &prepared, forwarded).await?;
            CreatedRelations::link_many2many(environment, schema, &ids, &relational).await?;
            CreatedRelations::attach_contents(environment, schema, &ids, &relational, &normalizer)
                .await?;
            CreatedRelations::create_children(environment, schema, &ids, relational).await?;
            let changed: BTreeSet<String> = schema
                .fields()
                .iter()
                .map(|field| field.name.clone())
                .collect();
            ChangePropagator::propagate_created(
                environment,
                model,
                &ids,
                changed,
                &prepared_fields,
            )
            .await?;
            ConstraintChecker::check(environment, model, &ids, None).await?;
            Ok(ids)
        })
    }

    async fn insert(
        environment: &mut Environment,
        schema: &ModelSchema,
        rows: &[FieldValues],
    ) -> Result<Vec<i64>, OrmError> {
        let columns: Vec<&FieldDefinition> = schema
            .column_fields()
            .filter(|field| {
                !ModelSchema::is_magic(&field.name)
                    || (field.name == ModelSchema::ID
                        && rows.iter().all(|row| row.contains(ModelSchema::ID)))
            })
            .filter(|field| rows.iter().any(|row| row.contains(&field.name)))
            .collect();
        let user = environment.context().user_value();
        let mut parameters = SqlParameters::new();
        let mut names = Vec::with_capacity(columns.len() + 2);
        let mut arrays = Vec::with_capacity(columns.len() + 2);
        let language = environment.context().language().to_owned();
        for field in &columns {
            let mut values = ColumnValues::for_field(field)?;
            for row in rows {
                let value = row.get(&field.name).unwrap_or(&Value::Null);
                if field.translation.is_translated() {
                    values.push(&TranslatedText::initial(value, &language))?;
                } else {
                    values.push(value)?;
                }
            }
            names.push(SqlIdentifier::quote(&field.name)?);
            arrays.push(parameters.push_array(values));
        }
        for audit_column in [ModelSchema::CREATE_UID, ModelSchema::WRITE_UID] {
            let mut values = ColumnValues::for_kind(&FieldKind::Integer)?;
            for _ in rows {
                values.push(&user)?;
            }
            names.push(SqlIdentifier::quote(audit_column)?);
            arrays.push(parameters.push_array(values));
        }
        let id_column = SqlIdentifier::quote(ModelSchema::ID)?;
        let sql = format!(
            "INSERT INTO {} ({}) SELECT * FROM unnest({}) RETURNING {id_column}",
            SqlIdentifier::quote(&schema.table)?,
            names.join(", "),
            arrays.join(", ")
        );
        let inserted = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        inserted
            .iter()
            .map(|row| row.try_get::<i64, _>(0).map_err(OrmError::from))
            .collect()
    }
}
