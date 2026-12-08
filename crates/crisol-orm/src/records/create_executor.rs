use std::collections::{BTreeMap, BTreeSet, HashMap};

use crisol_core::{
    BoxFuture, ComputeSource, CrisolError, FieldComputation, FieldDefinition, FieldKind,
    FieldValues, Value,
};
use sqlx::Row;

use super::{
    ChangePropagator, ComputeRunner, ConstraintChecker, DefaultResolver, InverseApplier,
    ParentPathMaintainer, ReadExecutor, RelatedValues, RelationalValues, SelectionResolver,
    TransientVacuum, ValuesNormalizer, ValuesValidator, WriteExecutor,
};
use crate::access::{NestedWriteGuard, Operation, RecordGuard};
use crate::sql::{ColumnValues, SqlIdentifier, SqlParameters, SqlStatement, TranslatedText};
use crate::{DependencyPath, Environment, FieldAttachments, ModelSchema, OrmError, StoredContent};

/// Creates records in bulk: delegation parents first (one create per parent
/// model), defaults, same-record computes, then one
/// `INSERT ... SELECT * FROM unnest(...)` per batch, whatever the row count.
/// One2many children are created together, batched across all parents.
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
            let rules = RecordGuard::rules(environment, model, &[Operation::CREATE]).await?;
            if let Some(field_access) = environment.field_access(model).await? {
                for row in &rows {
                    field_access.ensure_writable(row)?;
                }
            }
            for row in &rows {
                NestedWriteGuard::check(environment, model, row).await?;
            }
            let registry = environment.registry().clone();
            let observers = registry.record_observers(model);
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
            let mut selections = SelectionResolver::new();
            let mut normalized = Vec::with_capacity(rows.len());
            let mut forwarded = Vec::with_capacity(rows.len());
            for mut row in rows {
                normalizer.normalize(environment, schema, &mut row).await?;
                ValuesValidator::check_writable(schema, &row)?;
                selections.check(environment, schema, &row).await?;
                InverseApplier::apply(environment, schema, &[], &mut row).await?;
                forwarded.push(RelatedValues::split(schema, &mut row)?);
                normalized.push(row);
            }
            Self::create_parents(environment, schema, &mut normalized, &mut forwarded).await?;
            let path_inputs = Self::path_inputs(environment, schema, &normalized).await?;
            let mut prepared = Vec::with_capacity(normalized.len());
            let mut relational = Vec::with_capacity(normalized.len());
            let mut given = Vec::with_capacity(normalized.len());
            for row in normalized {
                let (row, relations, names) = Self::prepare(schema, &defaults, row)?;
                prepared.push(row);
                relational.push(relations);
                given.push(names);
            }
            let mut prepared_fields =
                Self::fill_related(environment, schema, &mut prepared, &given).await?;
            if Self::allocate_ids(environment, schema, &mut prepared).await? {
                prepared_fields.insert(ModelSchema::ID.to_owned());
            }
            Self::compute_missing(environment, schema, &mut prepared, &given, path_inputs).await?;
            for row in &prepared {
                ValuesValidator::check_required(schema, row)?;
            }
            let mut ids = Vec::with_capacity(prepared.len());
            for batch in prepared.chunks(Self::BATCH_SIZE) {
                let inserted = Self::insert(environment, schema, batch).await?;
                ParentPathMaintainer::after_create(environment, schema, &inserted).await?;
                ids.extend(inserted);
            }
            Self::write_linked(environment, schema, &prepared, forwarded).await?;
            Self::link_many2many(environment, schema, &ids, &relational).await?;
            Self::attach_contents(environment, schema, &ids, &relational, &normalizer).await?;
            Self::create_children(environment, schema, &ids, relational).await?;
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

    /// The values of the linked records the stored computed fields depend
    /// on (`"parent_id.lang"`), per row: one read per path for every row.
    async fn path_inputs(
        environment: &mut Environment,
        schema: &ModelSchema,
        rows: &[FieldValues],
    ) -> Result<Vec<FieldValues>, OrmError> {
        let mut inputs = vec![FieldValues::new(); rows.len()];
        let mut paths: BTreeSet<&str> = BTreeSet::new();
        for field in schema.same_record_computed_fields() {
            if let Some(FieldComputation::SameRecord { depends, .. }) = &field.computation {
                paths.extend(
                    depends
                        .iter()
                        .map(String::as_str)
                        .filter(|depend| depend.contains(DependencyPath::SEPARATOR)),
                );
            }
        }
        for path in paths {
            let link = DependencyPath::first_hop(path);
            let rest = &path[link.len() + 1..];
            let Some(comodel) = schema.field(link)?.kind.comodel() else {
                continue;
            };
            let targets: Vec<i64> = rows
                .iter()
                .filter_map(|row| row.get(link).and_then(Value::as_integer))
                .collect::<BTreeSet<i64>>()
                .into_iter()
                .collect();
            let linked: HashMap<i64, Value> =
                ReadExecutor::read_dependencies(environment, comodel, &targets, &[rest])
                    .await?
                    .into_iter()
                    .filter_map(|record| {
                        let id = record.get(ModelSchema::ID).and_then(Value::as_integer)?;
                        Some((id, record.get(rest).cloned().unwrap_or(Value::Null)))
                    })
                    .collect();
            for (row, input) in rows.iter().zip(inputs.iter_mut()) {
                let value = row
                    .get(link)
                    .and_then(Value::as_integer)
                    .and_then(|id| linked.get(&id))
                    .cloned()
                    .unwrap_or(Value::Null);
                input.insert(path, value);
            }
        }
        Ok(inputs)
    }

    /// The stored related fields the rows were not given, read before the
    /// INSERT through their links (one read per field, none when no row
    /// has a link): new rows are then written once, and the related
    /// refresh after the INSERT is left to the fields whose link is
    /// computed or whose value is translated. Answers the fields filled.
    async fn fill_related(
        environment: &mut Environment,
        schema: &ModelSchema,
        rows: &mut [FieldValues],
        given: &[Vec<String>],
    ) -> Result<BTreeSet<String>, OrmError> {
        let registry = environment.registry().clone();
        let mut filled = BTreeSet::new();
        for trigger in registry.related_triggers(&schema.name) {
            if trigger.hop != 0 || trigger.model != schema.name {
                continue;
            }
            let field = schema.field(&trigger.field)?;
            let Some(related) = &field.related else {
                continue;
            };
            let link = schema.field(&trigger.watched_field)?;
            let Some(comodel) = link.kind.comodel() else {
                continue;
            };
            let rest = related.path[1..].join(&DependencyPath::SEPARATOR.to_string());
            let target =
                DependencyPath::definition(&registry.models, registry.model(comodel)?, &rest)?;
            if link.is_computed()
                || field.translation.is_translated()
                || target.translation.is_translated()
            {
                continue;
            }
            let targets: Vec<i64> = rows
                .iter()
                .filter_map(|row| row.get(&link.name).and_then(Value::as_integer))
                .collect::<BTreeSet<i64>>()
                .into_iter()
                .collect();
            let values: HashMap<i64, Value> =
                ReadExecutor::read_dependencies(environment, comodel, &targets, &[&rest])
                    .await?
                    .into_iter()
                    .filter_map(|record| {
                        let id = record.get(ModelSchema::ID).and_then(Value::as_integer)?;
                        Some((id, record.get(&rest).cloned().unwrap_or(Value::Null)))
                    })
                    .collect();
            for (row, names) in rows.iter_mut().zip(given) {
                if names.contains(&field.name) {
                    continue;
                }
                let value = row
                    .get(&link.name)
                    .and_then(Value::as_integer)
                    .and_then(|id| values.get(&id))
                    .cloned()
                    .unwrap_or(Value::Null);
                row.insert(&field.name, value);
            }
            filled.insert(field.name.clone());
        }
        Ok(filled)
    }

    /// Takes the ids of the new rows from the table's sequence before the
    /// INSERT when stored fields computed by functions depend on `id`
    /// (`commercial_partner_id`), so they are computed with the other
    /// values instead of by an UPDATE of every new row. Not when a method
    /// computes such a field: it reads records, which do not exist yet.
    async fn allocate_ids(
        environment: &mut Environment,
        schema: &ModelSchema,
        rows: &mut [FieldValues],
    ) -> Result<bool, OrmError> {
        let computers: Vec<bool> = schema
            .same_record_computed_fields()
            .filter_map(|field| match &field.computation {
                Some(FieldComputation::SameRecord {
                    depends, computer, ..
                }) if depends.iter().any(|depend| depend == ModelSchema::ID) => {
                    Some(matches!(computer, ComputeSource::Method(_)))
                }
                _ => None,
            })
            .collect();
        if computers.is_empty() || computers.contains(&true) {
            return Ok(false);
        }
        let mut parameters = SqlParameters::new();
        let table = parameters.push_text(&SqlIdentifier::quote(&schema.table)?);
        let column = parameters.push_text(ModelSchema::ID);
        let count =
            parameters.push_value(&FieldKind::Integer, &Value::Integer(rows.len() as i64))?;
        let sql = format!(
            "SELECT nextval(pg_get_serial_sequence({table}, {column})) FROM generate_series(1, {count})"
        );
        let allocated = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        for (row, allocated) in rows.iter_mut().zip(allocated) {
            row.insert(
                ModelSchema::ID,
                Value::Integer(allocated.try_get::<i64, _>(0)?),
            );
        }
        Ok(true)
    }

    /// Checks a row, splits out its relations and contents and applies the
    /// defaults; answers the names of the fields the caller gave.
    fn prepare(
        schema: &ModelSchema,
        defaults: &DefaultResolver,
        mut row: FieldValues,
    ) -> Result<(FieldValues, RelationalValues, Vec<String>), OrmError> {
        ValuesValidator::check_writable(schema, &row)?;
        defaults.apply_links(schema, &mut row);
        let mut relations = RelationalValues {
            children: Vec::new(),
            links: Vec::new(),
            contents: Vec::new(),
        };
        for field in schema.fields().iter().filter(|field| !field.has_column()) {
            match (row.remove(&field.name), &field.kind) {
                (None, _) => {}
                (Some(Value::Children(children)), FieldKind::One2many { .. }) => {
                    relations.children.push((field.name.clone(), children));
                }
                (Some(Value::Ids(ids)), FieldKind::Many2many { .. }) => {
                    relations.links.push((field.name.clone(), ids))
                }
                (Some(Value::Text(reference)), kind) if kind.is_binary() => {
                    relations
                        .contents
                        .push((field.name.clone(), Some(reference)));
                }
                (Some(Value::Null), kind) if kind.is_binary() => {}
                (Some(other), _) => {
                    return Err(CrisolError::Validation(format!(
                        "`{}.{}` cannot be set from {other:?}",
                        schema.name, field.name
                    ))
                    .into());
                }
            }
        }
        let given: Vec<String> = row.field_names().map(str::to_owned).collect();
        defaults.apply(schema, &mut row);
        Ok((row, relations, given))
    }

    /// Computes the stored computed fields the rows were not given, field
    /// by field in dependency order, one batch per field, from the rows'
    /// values and the linked values their paths read.
    async fn compute_missing(
        environment: &mut Environment,
        schema: &ModelSchema,
        rows: &mut [FieldValues],
        given: &[Vec<String>],
        path_inputs: Vec<FieldValues>,
    ) -> Result<(), OrmError> {
        let fields: Vec<&FieldDefinition> = schema.same_record_computed_fields().collect();
        if fields.is_empty() {
            return Ok(());
        }
        let mut inputs: Vec<FieldValues> = rows
            .iter()
            .zip(path_inputs)
            .map(|(row, paths)| {
                let mut input = row.clone();
                for (path, value) in paths.iter() {
                    input.insert(path, value.clone());
                }
                input
            })
            .collect();
        for field in fields {
            let missing: Vec<usize> = (0..rows.len())
                .filter(|position| !given[*position].contains(&field.name))
                .collect();
            if missing.is_empty() {
                continue;
            }
            let values = if missing.len() == rows.len() {
                ComputeRunner::compute(environment, &schema.name, field, &inputs).await?
            } else {
                let subset: Vec<FieldValues> = missing
                    .iter()
                    .map(|position| inputs[*position].clone())
                    .collect();
                ComputeRunner::compute(environment, &schema.name, field, &subset).await?
            };
            for (position, value) in missing.into_iter().zip(values) {
                inputs[position].insert(&field.name, value.clone());
                rows[position].insert(&field.name, value);
            }
        }
        Ok(())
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
        let user = environment
            .context()
            .user_id()
            .map(Value::Integer)
            .unwrap_or(Value::Null);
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
        let sql = format!(
            "INSERT INTO {} ({}) SELECT * FROM unnest({}) RETURNING \"id\"",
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

    /// Delegation inheritance: creates the parent record of every row that
    /// does not link one yet, with its delegated values, in one create call
    /// per parent model, and links it.
    async fn create_parents(
        environment: &mut Environment,
        schema: &ModelSchema,
        rows: &mut [FieldValues],
        forwarded: &mut [BTreeMap<String, FieldValues>],
    ) -> Result<(), OrmError> {
        for delegation in &schema.delegations {
            let link = &delegation.link_field;
            let mut positions = Vec::new();
            let mut parent_rows = Vec::new();
            for (position, (row, linked)) in rows.iter().zip(forwarded.iter_mut()).enumerate() {
                if row.get(link).is_none_or(Value::is_null) {
                    positions.push(position);
                    parent_rows.push(linked.remove(link).unwrap_or_default());
                }
            }
            if parent_rows.is_empty() {
                continue;
            }
            let parent_ids =
                Self::create(environment, &delegation.parent_model, parent_rows).await?;
            for (position, parent_id) in positions.into_iter().zip(parent_ids) {
                rows[position].insert(link, Value::Integer(parent_id));
            }
        }
        Ok(())
    }

    /// Writes the related values of the new rows on the records their links
    /// point to, one write per distinct set of values.
    async fn write_linked(
        environment: &mut Environment,
        schema: &ModelSchema,
        rows: &[FieldValues],
        forwarded: Vec<BTreeMap<String, FieldValues>>,
    ) -> Result<(), OrmError> {
        let mut groups: Vec<(String, FieldValues, Vec<i64>)> = Vec::new();
        for (row, linked) in rows.iter().zip(forwarded) {
            for (link, values) in linked {
                let Some(target) = row.get(&link).and_then(Value::as_integer) else {
                    continue;
                };
                match groups.iter_mut().find(|(known_link, known_values, _)| {
                    known_link == &link && known_values == &values
                }) {
                    Some((_, _, targets)) => targets.push(target),
                    None => groups.push((link, values, vec![target])),
                }
            }
        }
        for (link, values, targets) in groups {
            if let Some(comodel) = schema.field(&link)?.kind.comodel() {
                WriteExecutor::write(environment, comodel, &targets, values).await?;
            }
        }
        Ok(())
    }

    async fn link_many2many(
        environment: &mut Environment,
        schema: &ModelSchema,
        ids: &[i64],
        relational: &[RelationalValues],
    ) -> Result<(), OrmError> {
        let mut pairs: BTreeMap<&str, (Vec<i64>, Vec<i64>)> = BTreeMap::new();
        for (id, relations) in ids.iter().zip(relational) {
            for (field_name, linked) in &relations.links {
                let entry = pairs.entry(field_name.as_str()).or_default();
                for linked_id in linked {
                    entry.0.push(*id);
                    entry.1.push(*linked_id);
                }
            }
        }
        for (field_name, (owners, targets)) in pairs {
            let field = schema.field(field_name)?;
            if let FieldKind::Many2many {
                relation,
                column,
                comodel_column,
                ..
            } = &field.kind
            {
                let mut parameters = SqlParameters::new();
                let owners = parameters.push_ids(&owners);
                let targets = parameters.push_ids(&targets);
                let sql = format!(
                    "INSERT INTO {} ({}, {}) SELECT * FROM unnest({owners}, {targets}) ON CONFLICT DO NOTHING",
                    SqlIdentifier::quote(relation)?,
                    SqlIdentifier::quote(column)?,
                    SqlIdentifier::quote(comodel_column)?
                );
                environment
                    .execute(SqlStatement::new(sql, parameters))
                    .await?;
            }
        }
        Ok(())
    }

    /// One `ir.attachment` row per new record and binary field, one
    /// statement per field.
    async fn attach_contents(
        environment: &mut Environment,
        schema: &ModelSchema,
        ids: &[i64],
        relational: &[RelationalValues],
        normalizer: &ValuesNormalizer,
    ) -> Result<(), OrmError> {
        let mut by_field: BTreeMap<&str, Vec<(i64, Option<&StoredContent>)>> = BTreeMap::new();
        for (id, relations) in ids.iter().zip(relational) {
            for (field_name, reference) in &relations.contents {
                let content = reference
                    .as_deref()
                    .and_then(|reference| normalizer.content(reference));
                by_field
                    .entry(field_name.as_str())
                    .or_default()
                    .push((*id, content));
            }
        }
        for (field_name, entries) in by_field {
            FieldAttachments::replace_each(environment, &schema.name, field_name, &entries).await?;
        }
        Ok(())
    }

    async fn create_children(
        environment: &mut Environment,
        schema: &ModelSchema,
        ids: &[i64],
        relational: Vec<RelationalValues>,
    ) -> Result<(), OrmError> {
        let mut grouped: BTreeMap<String, Vec<FieldValues>> = BTreeMap::new();
        for (id, relations) in ids.iter().zip(relational) {
            for (field_name, children) in relations.children {
                let field = schema.field(&field_name)?;
                if let FieldKind::One2many { inverse, .. } = &field.kind {
                    let rows = grouped.entry(field_name.clone()).or_default();
                    rows.extend(children.into_iter().map(|child| child.with(inverse, *id)));
                }
            }
        }
        for (field_name, rows) in grouped {
            if let Some(comodel) = schema.field(&field_name)?.kind.comodel() {
                Self::create(environment, comodel, rows).await?;
            }
        }
        Ok(())
    }
}
