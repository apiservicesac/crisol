use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use crisol_core::{FieldComputation, FieldDefinition, FieldPath, FieldValues, Value};

use super::{RelatedReader, StoredValuesReader};
use crate::access::{AccessRule, Operation, RecordGuard};
use crate::records::ComputeRunner;
use crate::registry::ComputeOrder;
use crate::{DependencyPath, Environment, ModelSchema, OrmError, Registry};

pub(crate) struct ReadExecutor;

impl ReadExecutor {
    pub(crate) async fn read(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        field_names: &[&str],
    ) -> Result<Vec<FieldValues>, OrmError> {
        let rules = RecordGuard::rules(environment, model, &[Operation::Read]).await?;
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

    pub(crate) async fn read_dependencies<'p>(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        dependencies: impl IntoIterator<Item = &'p FieldPath>,
    ) -> Result<Vec<FieldValues>, OrmError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let fields: Vec<Cow<'_, FieldDefinition>> = dependencies
            .into_iter()
            .map(|dependency| {
                DependencyPath::definition(&registry.models, schema, dependency).map(Cow::Owned)
            })
            .collect::<Result<_, _>>()?;
        let records = Self::read_fields(environment, model, ids, fields, None).await?;
        Ok(Self::in_order(ids, records))
    }

    pub(crate) async fn read_unchecked(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        field_names: &[&str],
    ) -> Result<Vec<FieldValues>, OrmError> {
        Self::read_names(environment, model, ids, field_names, None).await
    }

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
        let fields: Vec<Cow<'_, FieldDefinition>> = if field_names.is_empty() {
            schema.fields().iter().map(Cow::Borrowed).collect()
        } else {
            field_names
                .iter()
                .map(|name| schema.field(name).map(Cow::Borrowed))
                .collect::<Result<_, _>>()?
        };
        let records = Self::read_fields(environment, model, ids, fields, guard).await?;
        Ok(Self::in_order(ids, records))
    }

    fn in_order(ids: &[i64], mut records: HashMap<i64, FieldValues>) -> Vec<FieldValues> {
        if records.len() == ids.len() {
            return ids.iter().filter_map(|id| records.remove(id)).collect();
        }
        ids.iter()
            .filter_map(|id| records.get(id).cloned())
            .collect()
    }

    pub(crate) async fn read_fields(
        environment: &mut Environment,
        model: &str,
        ids: &[i64],
        fields: Vec<Cow<'_, FieldDefinition>>,
        guard: Option<&[Arc<AccessRule>]>,
    ) -> Result<HashMap<i64, FieldValues>, OrmError> {
        let registry = environment.registry().clone();
        let schema = registry.model(model)?;
        let (fields, dependencies) = Self::with_dependencies(&registry, schema, fields)?;
        let fields: Vec<&FieldDefinition> = fields.iter().map(AsRef::as_ref).collect();
        let fields = fields.as_slice();
        let mut columns: Vec<&FieldDefinition> = fields
            .iter()
            .copied()
            .filter(|field| field.has_column() && field.name != ModelSchema::ID)
            .collect();
        let related: Vec<&FieldDefinition> = fields
            .iter()
            .copied()
            .filter(|field| field.is_related_through_path())
            .collect();
        let mut hidden_links = Vec::new();
        for link in related
            .iter()
            .filter_map(|field| field.related.as_ref())
            .map(|related| related.link())
        {
            if !columns.iter().any(|column| column.name == link) {
                columns.push(schema.field(link)?);
                hidden_links.push(link.to_owned());
            }
        }
        let mut records =
            StoredValuesReader::read_columns(environment, schema, ids, &columns, guard).await?;
        let mut contents = Vec::new();
        for field in fields.iter().copied().filter(|field| {
            !field.has_column() && !field.is_related_through_path() && !field.is_computed_on_read()
        }) {
            if field.kind.is_binary() {
                contents.push(field);
            } else {
                StoredValuesReader::read_relation(environment, field, ids, &mut records).await?;
            }
        }
        StoredValuesReader::read_contents(environment, model, ids, &contents, &mut records).await?;
        RelatedReader::read_related(environment, schema, &related, &mut records).await?;
        Self::compute_on_read(environment, model, fields, &mut records).await?;
        for record in records.values_mut() {
            for name in hidden_links
                .iter()
                .map(String::as_str)
                .chain(dependencies.iter().map(FieldPath::as_str))
            {
                record.remove(name);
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

    fn with_dependencies<'a>(
        registry: &Registry,
        schema: &ModelSchema,
        fields: Vec<Cow<'a, FieldDefinition>>,
    ) -> Result<(Vec<Cow<'a, FieldDefinition>>, Vec<FieldPath>), OrmError> {
        let mut all = fields;
        let mut added = Vec::new();
        let mut position = 0;
        while position < all.len() {
            if let Some(FieldComputation::SameRecord {
                depends,
                stored: false,
                ..
            }) = &all[position].computation
            {
                let unknown: Vec<FieldPath> = depends
                    .iter()
                    .filter(|depend| {
                        depend.as_str() != ModelSchema::ID
                            && !all
                                .iter()
                                .any(|definition| definition.name == depend.as_str())
                    })
                    .cloned()
                    .collect();
                for depend in unknown {
                    let known = all
                        .iter()
                        .any(|definition| definition.name == depend.as_str());
                    if !known {
                        all.push(Cow::Owned(DependencyPath::definition(
                            &registry.models,
                            schema,
                            &depend,
                        )?));
                        added.push(depend);
                    }
                }
            }
            position += 1;
        }
        Ok((all, added))
    }

    async fn compute_on_read(
        environment: &mut Environment,
        model: &str,
        fields: &[&FieldDefinition],
        records: &mut HashMap<i64, FieldValues>,
    ) -> Result<(), OrmError> {
        let ordered = ComputeOrder::sort(
            fields
                .iter()
                .copied()
                .filter(|field| field.is_computed_on_read()),
        );
        if ordered.is_empty() {
            return Ok(());
        }
        let mut batch: Vec<FieldValues> = records
            .drain()
            .map(|(id, mut record)| {
                record.insert(ModelSchema::ID, Value::Integer(id));
                record
            })
            .collect();
        for field in ordered {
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
}
