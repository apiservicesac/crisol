use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use crisol_core::{FieldComputation, FieldDefinition, FieldKind, FieldValues, RelatedField, Value};
use sqlx::Row;

use super::ComputeRunner;
use crate::access::{AccessRule, Operation, RecordGuard};
use crate::sql::{RowDecoder, SqlIdentifier, SqlParameters, SqlStatement};
use crate::{DependencyPath, Environment, FieldAttachments, ModelSchema, OrmError, Registry};

/// Reads records: one SELECT for the columns plus one per x2many field and
/// one per related hop. Only requested fields are loaded; there is no
/// implicit prefetch.
pub(crate) struct ReadExecutor;

impl ReadExecutor {
    /// Reads with the company rule and, when access is enforced, the read
    /// rule applied; hidden fields are left out of the result.
    pub(crate) async fn read(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        field_names: &[&str],
    ) -> Result<Vec<FieldValues>, OrmError> {
        let rules = RecordGuard::rules(environment, model, &[Operation::READ]).await?;
        let field_access = environment.field_access(model).await?;
        match field_access.filter(|access| !access.is_unrestricted()) {
            Some(access) => {
                let registry = environment.registry().clone();
                let schema = registry.model(model)?;
                let mut visible: Vec<&str> = if field_names.is_empty() {
                    schema
                        .fields()
                        .iter()
                        .map(|field| field.name.as_str())
                        .filter(|field_name| !access.is_hidden(field_name))
                        .collect()
                } else {
                    field_names
                        .iter()
                        .copied()
                        .filter(|field_name| !access.is_hidden(field_name))
                        .collect()
                };
                if visible.is_empty() {
                    visible.push(ModelSchema::ID);
                }
                Self::read_names(environment, model, ids, &visible, Some(&rules)).await
            }
            None => Self::read_names(environment, model, ids, field_names, Some(&rules)).await,
        }
    }

    /// Reads the dependencies of computed fields, without record rules:
    /// fields of the model or paths through many2one fields
    /// (`"parent_id.lang"`, see `DependencyPath`).
    pub(crate) async fn read_dependencies(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        dependencies: &[&str],
    ) -> Result<Vec<FieldValues>, OrmError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let fields: Vec<FieldDefinition> = dependencies
            .iter()
            .map(|dependency| DependencyPath::definition(&registry.models, schema, dependency))
            .collect::<Result<_, _>>()?;
        let records = Self::read_fields(environment, model, ids, &fields, None).await?;
        Ok(ids
            .iter()
            .filter_map(|id| records.get(id).cloned())
            .collect())
    }

    /// Reads without record rules, for the ORM's own recomputations.
    pub(crate) async fn read_unchecked(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        field_names: &[&str],
    ) -> Result<Vec<FieldValues>, OrmError> {
        Self::read_names(environment, model, ids, field_names, None).await
    }

    /// Reads fields by name; with `guard`, the company rule and those rules
    /// are checked by the SELECT of the columns itself.
    async fn read_names(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        field_names: &[&str],
        guard: Option<&[Arc<AccessRule>]>,
    ) -> Result<Vec<FieldValues>, OrmError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let fields: Vec<FieldDefinition> = if field_names.is_empty() {
            schema.fields().to_vec()
        } else {
            field_names
                .iter()
                .map(|name| schema.field(name).cloned())
                .collect::<Result<_, _>>()?
        };
        let records = Self::read_fields(environment, model, ids, &fields, guard).await?;
        Ok(ids
            .iter()
            .filter_map(|id| records.get(id).cloned())
            .collect())
    }

    /// Reads field definitions by id: one SELECT for the columns, one per
    /// x2many field and, for related fields, one per hop shared by every
    /// field that follows the same many2one. With `guard`, the SELECT of
    /// the columns also checks the company rule and the rules (Odoo reads
    /// with its record rules in the query too), failing before anything
    /// else is read.
    async fn read_fields(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        fields: &[FieldDefinition],
        guard: Option<&[Arc<AccessRule>]>,
    ) -> Result<HashMap<i64, FieldValues>, OrmError> {
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let (fields, dependencies) = Self::with_dependencies(&registry, schema, fields)?;
        let fields = fields.as_slice();
        let mut columns: Vec<&FieldDefinition> = fields
            .iter()
            .filter(|field| field.has_column() && field.name != ModelSchema::ID)
            .collect();
        let related: Vec<&FieldDefinition> = fields
            .iter()
            .filter(|field| field.is_related_through_path())
            .collect();
        let mut hidden_links = Vec::new();
        for field in &related {
            let link = field.related.as_ref().map_or("", |related| related.link());
            if !columns.iter().any(|column| column.name == link) {
                columns.push(schema.field(link)?);
                hidden_links.push(link.to_owned());
            }
        }
        let mut records = Self::read_columns(environment, schema, ids, &columns, guard).await?;
        let mut contents = Vec::new();
        for field in fields.iter().filter(|field| {
            !field.has_column() && !field.is_related_through_path() && !field.is_computed_on_read()
        }) {
            if field.kind.is_binary() {
                contents.push(field);
            } else {
                Self::read_relation(environment, field, ids, &mut records).await?;
            }
        }
        Self::read_contents(environment, model, ids, &contents, &mut records).await?;
        Self::read_related(environment, schema, &related, &mut records).await?;
        Self::compute_on_read(environment, model, fields, &mut records).await?;
        for record in records.values_mut() {
            for link in hidden_links.iter().chain(&dependencies) {
                record.remove(link);
            }
        }
        let missing: Vec<i64> = ids
            .iter()
            .copied()
            .filter(|id| !records.contains_key(id))
            .collect();
        if !missing.is_empty() {
            return Err(OrmError::MissingRecords {
                model: model.to_owned(),
                ids: missing,
            });
        }
        Ok(records)
    }

    /// The fields to read plus the dependencies of the fields computed on
    /// read that were not asked for (their names are returned to drop them
    /// from the result), dependencies of dependencies included.
    fn with_dependencies(
        registry: &Registry,
        schema: &ModelSchema,
        fields: &[FieldDefinition],
    ) -> Result<(Vec<FieldDefinition>, Vec<String>), OrmError> {
        let mut all = fields.to_vec();
        let mut added = Vec::new();
        let mut position = 0;
        while position < all.len() {
            if let Some(FieldComputation::SameRecord {
                depends,
                stored: false,
                ..
            }) = &all[position].computation
            {
                for depend in depends.clone() {
                    let known = depend == ModelSchema::ID
                        || all.iter().any(|definition| definition.name == depend);
                    if !known {
                        all.push(DependencyPath::definition(
                            &registry.models,
                            schema,
                            &depend,
                        )?);
                        added.push(depend);
                    }
                }
            }
            position += 1;
        }
        Ok((all, added))
    }

    /// Computes the fields computed on read, each after the computed fields
    /// it depends on, from the values already read: one batch per field.
    async fn compute_on_read(
        environment: &mut Environment,
        model: &str,
        fields: &[FieldDefinition],
        records: &mut HashMap<i64, FieldValues>,
    ) -> Result<(), OrmError> {
        let mut pending: Vec<&FieldDefinition> = fields
            .iter()
            .filter(|field| field.is_computed_on_read())
            .collect();
        if pending.is_empty() {
            return Ok(());
        }
        let mut batch: Vec<FieldValues> = records
            .drain()
            .map(|(id, mut record)| {
                record.insert(ModelSchema::ID, Value::Integer(id));
                record
            })
            .collect();
        while !pending.is_empty() {
            let position = pending
                .iter()
                .position(|field| {
                    let Some(FieldComputation::SameRecord { depends, .. }) = &field.computation
                    else {
                        return true;
                    };
                    !depends.iter().any(|depend| {
                        pending
                            .iter()
                            .any(|other| &other.name == depend && other.name != field.name)
                    })
                })
                .unwrap_or(0);
            let field = pending.remove(position);
            let values = ComputeRunner::compute(environment, model, field, &batch).await?;
            for (record, value) in batch.iter_mut().zip(values) {
                record.insert(&field.name, value);
            }
        }
        for record in batch {
            if let Some(id) = record.get(ModelSchema::ID).and_then(Value::as_integer) {
                records.insert(id, record);
            }
        }
        Ok(())
    }

    /// Follows the first hop of each related field, grouped by many2one, and
    /// reads the rest of the path on the linked records in one batch.
    async fn read_related(
        environment: &mut Environment,
        schema: &ModelSchema,
        related: &[&FieldDefinition],
        records: &mut HashMap<i64, FieldValues>,
    ) -> Result<(), OrmError> {
        let mut by_link: BTreeMap<&str, Vec<&FieldDefinition>> = BTreeMap::new();
        for field in related {
            if let Some(path) = &field.related {
                by_link.entry(path.link()).or_default().push(field);
            }
        }
        for (link, group) in by_link {
            let Some(comodel) = schema.field(link)?.kind.comodel() else {
                continue;
            };
            let targets: Vec<i64> = records
                .values()
                .filter_map(|record| record.get(link).and_then(Value::as_integer))
                .collect::<BTreeSet<i64>>()
                .into_iter()
                .collect();
            let remainders: Vec<FieldDefinition> = group
                .iter()
                .map(|field| Self::remainder(environment, comodel, field))
                .collect::<Result<_, _>>()?;
            let mut unique: Vec<FieldDefinition> = Vec::with_capacity(remainders.len());
            for remainder in &remainders {
                if !unique.iter().any(|known| known.name == remainder.name) {
                    unique.push(remainder.clone());
                }
            }
            let linked = if targets.is_empty() {
                HashMap::new()
            } else {
                Box::pin(Self::read_fields(
                    environment,
                    comodel,
                    &targets,
                    &unique,
                    None,
                ))
                .await?
            };
            for record in records.values_mut() {
                let target = record
                    .get(link)
                    .and_then(Value::as_integer)
                    .and_then(|id| linked.get(&id));
                for (field, remainder) in group.iter().zip(&remainders) {
                    let value = match target.and_then(|values| values.get(&remainder.name)) {
                        Some(value) => value.clone(),
                        None if field.kind.is_relational() && !field.kind.has_column() => {
                            Value::Ids(Vec::new())
                        }
                        None => Value::Null,
                    };
                    record.insert(&field.name, value);
                }
            }
        }
        Ok(())
    }

    /// The field to read on the linked model: the last field itself, or a
    /// related field over the rest of the path.
    fn remainder(
        environment: &Environment,
        comodel: &str,
        field: &FieldDefinition,
    ) -> Result<FieldDefinition, OrmError> {
        let rest = field
            .related
            .as_ref()
            .map(|related| related.path[1..].to_vec())
            .unwrap_or_default();
        if let [single] = rest.as_slice() {
            return Ok(environment
                .registry()
                .model(comodel)?
                .field(single)?
                .clone());
        }
        let mut remainder = field.clone();
        remainder.name = rest.join(".");
        remainder.related = Some(RelatedField {
            path: rest,
            stored: false,
            delegated_through: None,
        });
        Ok(remainder)
    }

    async fn read_columns(
        environment: &mut Environment,
        schema: &ModelSchema,
        ids: &[i64],
        columns: &[&FieldDefinition],
        guard: Option<&[Arc<AccessRule>]>,
    ) -> Result<HashMap<i64, FieldValues>, OrmError> {
        let mut selected = vec!["\"id\"".to_owned()];
        for field in columns {
            selected.push(SqlIdentifier::quote(&field.name)?);
        }
        let mut parameters = SqlParameters::new();
        let allowed = match guard {
            Some(rules) => RecordGuard::condition(environment, schema, rules, &mut parameters)?,
            None => None,
        };
        let checked = allowed.is_some();
        if let Some(allowed) = allowed {
            selected.push(format!("({allowed}) IS NOT FALSE"));
        }
        let placeholder = parameters.push_ids(ids);
        let sql = format!(
            "SELECT {} FROM {} {alias} WHERE {alias}.\"id\" = ANY({placeholder})",
            selected.join(", "),
            SqlIdentifier::quote(&schema.table)?,
            alias = RecordGuard::ALIAS
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, parameters))
            .await?;
        if checked {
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
                return Err(RecordGuard::refuse(
                    &schema.name,
                    guard.unwrap_or_default(),
                    denied,
                ));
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

    /// Binary fields: the content reference of each record's attachment, one
    /// query for all of them.
    async fn read_contents(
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

    async fn read_relation(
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
                format!(
                    "SELECT {inverse}, \"id\" FROM {} WHERE {inverse} = ANY({placeholder}) ORDER BY \"id\"",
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
