use std::collections::BTreeMap;

use crisol_core::{CrisolError, FieldKind, FieldValues, Value};

use super::CreateExecutor;
use crate::records::{Many2manyTable, RelationalValues, ValuesNormalizer, WriteExecutor};
use crate::{Environment, FieldAttachments, ModelSchema, OrmError, StoredContent};

pub(crate) struct CreatedRelations;

impl CreatedRelations {
    pub(crate) async fn create_parents(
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
                CreateExecutor::create(environment, &delegation.parent_model, parent_rows).await?;
            for (position, parent_id) in positions.into_iter().zip(parent_ids) {
                rows[position].insert(link, Value::Integer(parent_id));
            }
        }
        Ok(())
    }

    pub(crate) async fn write_linked(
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

    pub(crate) async fn link_many2many(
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
            Many2manyTable::of(schema, field_name)?
                .link(environment, &owners, &targets)
                .await?;
        }
        Ok(())
    }

    pub(crate) async fn attach_contents(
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

    pub(crate) async fn create_children(
        environment: &mut Environment,
        schema: &ModelSchema,
        ids: &[i64],
        relational: Vec<RelationalValues>,
    ) -> Result<(), OrmError> {
        let mut grouped: BTreeMap<String, Vec<FieldValues>> = BTreeMap::new();
        for (id, relations) in ids.iter().zip(relational) {
            for (field_name, children) in relations.children {
                let field = schema.field(&field_name)?;
                let FieldKind::One2many { inverse, .. } = &field.kind else {
                    return Err(Self::not_relational(schema, &field_name));
                };
                let rows = grouped.entry(field_name.clone()).or_default();
                rows.extend(children.into_iter().map(|child| child.with(inverse, *id)));
            }
        }
        for (field_name, rows) in grouped {
            let Some(comodel) = schema.field(&field_name)?.kind.comodel() else {
                return Err(Self::not_relational(schema, &field_name));
            };
            CreateExecutor::create(environment, comodel, rows).await?;
        }
        Ok(())
    }

    fn not_relational(schema: &ModelSchema, field_name: &str) -> OrmError {
        CrisolError::Internal(format!(
            "`{}.{field_name}` was sorted as a relation but is not one",
            schema.name
        ))
        .into()
    }
}
