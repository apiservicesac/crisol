use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use crisol_core::{BoxFuture, CrisolError, FieldKind, FieldValues, Value};

use super::{
    ChangeOrigin, ChangePropagator, ConstraintChecker, CreateExecutor, InverseApplier,
    ParentPathMaintainer, ReadExecutor, RelatedValues, SelectionResolver, ValuesNormalizer,
    ValuesValidator,
};
use crate::access::{NestedWriteGuard, Operation, RecordGuard};
use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement, TranslatedText};
use crate::{Environment, FieldAttachments, ModelSchema, OrmError, RecordObserver};

/// Writes the same values on many records: one UPDATE for the columns, then
/// many2many replacement, new one2many children, related and delegated values
/// on the linked records, and change propagation.
pub(crate) struct WriteExecutor;

impl WriteExecutor {
    pub(crate) const ACTIVE_FIELD: &'static str = "active";

    pub(crate) fn write<'a>(
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
        values: FieldValues,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::write_records(environment, model, ids, values))
    }

    async fn write_records(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        values: FieldValues,
    ) -> Result<(), OrmError> {
        if ids.is_empty() || values.is_empty() {
            return Ok(());
        }
        let operations = Self::operations(&values);
        let rules = RecordGuard::rules(environment, model, &operations).await?;
        if let Some(field_access) = environment.field_access(model).await? {
            field_access.ensure_writable(&values)?;
        }
        RecordGuard::ensure(environment, model, ids, &rules).await?;
        NestedWriteGuard::check(environment, model, &values).await?;
        let registry = environment.registry().clone();
        let observers = registry.record_observers(model);
        let written = environment
            .as_superuser(async |environment| {
                Self::write_observed(environment, model, ids, &values, &observers).await
            })
            .await;
        let previous = written?;
        RecordGuard::ensure_after(environment, model, ids, &rules).await?;
        environment.records_changed(model).await?;
        for observer in observers {
            observer
                .written(environment, model, &previous, &values)
                .await?;
        }
        Ok(())
    }

    /// Reads what the observers want, then writes; answers what was read.
    async fn write_observed(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        values: &FieldValues,
        observers: &[Arc<dyn RecordObserver>],
    ) -> Result<Vec<FieldValues>, OrmError> {
        let previous = Self::previous_values(environment, model, ids, values, observers).await?;
        Self::write_with_inverse_inputs(environment, model, ids, values.clone()).await?;
        Ok(previous)
    }

    /// The values the observers want before the write, of the written
    /// fields they watch, with each record's id; read as the superuser.
    async fn previous_values(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        values: &FieldValues,
        observers: &[Arc<dyn RecordObserver>],
    ) -> Result<Vec<FieldValues>, OrmError> {
        if observers.is_empty() {
            return Ok(Vec::new());
        }
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let mut names: BTreeSet<String> = BTreeSet::new();
        for observer in observers {
            names.extend(
                observer
                    .previous_fields(schema)
                    .into_iter()
                    .filter(|name| values.contains(name)),
            );
        }
        names.insert(ModelSchema::ID.to_owned());
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        ReadExecutor::read(environment, model, ids, &names).await
    }

    /// Writing `active` alone archives or restores (operation `archive`);
    /// any other field needs `write`.
    fn operations(values: &FieldValues) -> Vec<&'static str> {
        let mut operations = Vec::with_capacity(2);
        if values
            .field_names()
            .any(|field_name| field_name != Self::ACTIVE_FIELD)
        {
            operations.push(Operation::WRITE);
        }
        if values.contains(Self::ACTIVE_FIELD) {
            operations.push(Operation::ARCHIVE);
        }
        operations
    }

    /// Writes the records; when the inverses of the written fields read
    /// stored fields the values lack, each record is written with its own
    /// current values of them, so each inverse sees its record.
    async fn write_with_inverse_inputs(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        values: FieldValues,
    ) -> Result<(), OrmError> {
        let registry = environment.registry().clone();
        let inputs = InverseApplier::missing_inputs(registry.model(model)?, &values);
        if inputs.is_empty() {
            return Self::write_unguarded(environment, model, ids, values).await;
        }
        let names: Vec<&str> = inputs.iter().map(String::as_str).collect();
        for id in ids {
            let current =
                ReadExecutor::read_dependencies(environment, model, &[*id], &names).await?;
            let mut record_values = values.clone();
            for name in &names {
                let value = current
                    .first()
                    .and_then(|row| row.get(name))
                    .cloned()
                    .unwrap_or(Value::Null);
                record_values.insert(name, value);
            }
            Self::write_unguarded(environment, model, std::slice::from_ref(id), record_values)
                .await?;
        }
        Ok(())
    }

    async fn write_unguarded(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        mut values: FieldValues,
    ) -> Result<(), OrmError> {
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        ValuesValidator::check_writable(schema, &values)?;
        SelectionResolver::new()
            .check(environment, schema, &values)
            .await?;
        let mut normalizer = ValuesNormalizer::new();
        normalizer
            .normalize(environment, schema, &mut values)
            .await?;
        InverseApplier::apply(environment, schema, ids, &mut values).await?;
        let changed: BTreeSet<String> = values.field_names().map(str::to_owned).collect();
        let forwarded = RelatedValues::split(schema, &mut values)?;
        let mut previous_parents = HashMap::new();
        for trigger in registry.aggregate_triggers(model) {
            if values.contains(&trigger.inverse_field) {
                let parents = ChangePropagator::current_parents(
                    environment,
                    model,
                    &trigger.inverse_field,
                    ids,
                )
                .await?;
                previous_parents.insert(trigger.inverse_field.clone(), parents);
            }
        }
        let mut relations = Vec::new();
        for field in schema.fields().iter().filter(|field| !field.has_column()) {
            if let Some(value) = values.remove(&field.name) {
                relations.push((field.name.clone(), value));
            }
        }
        let moved_parent = schema
            .parent_store
            .as_ref()
            .and_then(|parent_name| values.get(parent_name))
            .cloned();
        if let Some(parent) = &moved_parent {
            ParentPathMaintainer::check_move(environment, schema, ids, parent).await?;
        }
        Self::update_columns(environment, schema, ids, &values).await?;
        if moved_parent.is_some() {
            ParentPathMaintainer::after_move(environment, schema, ids).await?;
        }
        for (field_name, value) in relations {
            Self::write_relation(environment, schema, ids, &field_name, value, &normalizer).await?;
        }
        for (link, linked_values) in forwarded {
            Self::write_linked(environment, schema, ids, &link, linked_values).await?;
        }
        ChangePropagator::propagate(
            environment,
            model,
            ids,
            changed.clone(),
            previous_parents,
            ChangeOrigin::Write,
        )
        .await?;
        ConstraintChecker::check(environment, model, ids, Some(&changed)).await
    }

    /// Writes related and delegated values on the records the link points to:
    /// one query for the distinct links, then one write on the linked model.
    async fn write_linked(
        environment: &mut Environment,
        schema: &ModelSchema,
        ids: &[i64],
        link: &str,
        values: FieldValues,
    ) -> Result<(), OrmError> {
        let Some(comodel) = schema.field(link)?.kind.comodel() else {
            return Ok(());
        };
        let targets =
            ChangePropagator::current_parents(environment, &schema.name, link, ids).await?;
        Self::write(environment, comodel, &targets, values).await
    }

    async fn update_columns(
        environment: &mut Environment,
        schema: &ModelSchema,
        ids: &[i64],
        values: &FieldValues,
    ) -> Result<(), OrmError> {
        let mut parameters = SqlParameters::new();
        let mut assignments = Vec::with_capacity(values.len() + 2);
        let language = environment.context().language().to_owned();
        for (field_name, value) in values.iter() {
            let field = schema.field(field_name)?;
            let column = SqlIdentifier::quote(field_name)?;
            if field.translation.is_by_terms() && language == TranslatedText::SOURCE_LANGUAGE {
                assignments.push(TranslatedText::source_assignment(
                    &column,
                    value,
                    &mut parameters,
                ));
                continue;
            }
            if field.translation.is_translated() {
                assignments.push(TranslatedText::assignment(
                    &column,
                    value,
                    &language,
                    &mut parameters,
                ));
                continue;
            }
            assignments.push(format!(
                "{column} = {}",
                parameters.push_value(&field.kind, value)?
            ));
        }
        assignments.push("\"write_date\" = now()".to_owned());
        let user = environment
            .context()
            .user_id()
            .map(Value::Integer)
            .unwrap_or(Value::Null);
        assignments.push(format!(
            "\"write_uid\" = {}",
            parameters.push_value(&FieldKind::Integer, &user)?
        ));
        let placeholder = parameters.push_ids(ids);
        let sql = format!(
            "UPDATE {} SET {} WHERE \"id\" = ANY({placeholder})",
            SqlIdentifier::quote(&schema.table)?,
            assignments.join(", ")
        );
        environment
            .execute(SqlStatement::new(sql, parameters))
            .await?;
        Ok(())
    }

    async fn write_relation(
        environment: &mut Environment,
        schema: &ModelSchema,
        ids: &[i64],
        field_name: &str,
        value: Value,
        normalizer: &ValuesNormalizer,
    ) -> Result<(), OrmError> {
        let field = schema.field(field_name)?;
        match (&field.kind, value) {
            (kind, Value::Text(reference)) if kind.is_binary() => {
                let content = normalizer.content(&reference);
                FieldAttachments::replace(environment, &schema.name, field_name, ids, content)
                    .await?;
            }
            (kind, Value::Null) if kind.is_binary() => {
                FieldAttachments::replace(environment, &schema.name, field_name, ids, None).await?;
            }
            (
                FieldKind::Many2many {
                    relation,
                    column,
                    comodel_column,
                    ..
                },
                Value::Ids(linked),
            ) => {
                let mut seen = BTreeSet::new();
                let linked: Vec<i64> = linked.into_iter().filter(|id| seen.insert(*id)).collect();
                let relation = SqlIdentifier::quote(relation)?;
                let column = SqlIdentifier::quote(column)?;
                let comodel_column = SqlIdentifier::quote(comodel_column)?;
                let mut parameters = SqlParameters::new();
                let placeholder = parameters.push_ids(ids);
                let delete = format!("DELETE FROM {relation} WHERE {column} = ANY({placeholder})");
                environment
                    .execute(SqlStatement::new(delete, parameters))
                    .await?;
                let owners: Vec<i64> = ids
                    .iter()
                    .flat_map(|id| std::iter::repeat_n(*id, linked.len()))
                    .collect();
                let targets: Vec<i64> = ids.iter().flat_map(|_| linked.iter().copied()).collect();
                let mut parameters = SqlParameters::new();
                let owners = parameters.push_ids(&owners);
                let targets = parameters.push_ids(&targets);
                let insert = format!(
                    "INSERT INTO {relation} ({column}, {comodel_column}) SELECT * FROM unnest({owners}, {targets})"
                );
                environment
                    .execute(SqlStatement::new(insert, parameters))
                    .await?;
            }
            (FieldKind::One2many { comodel, inverse }, Value::Children(children)) => {
                let rows = ids
                    .iter()
                    .flat_map(|id| {
                        children
                            .iter()
                            .map(move |child| child.clone().with(inverse, *id))
                    })
                    .collect();
                CreateExecutor::create(environment, comodel, rows).await?;
            }
            (_, other) => {
                return Err(CrisolError::Validation(format!(
                    "`{}.{field_name}` cannot be set from {other:?}",
                    schema.name
                ))
                .into());
            }
        }
        Ok(())
    }
}
