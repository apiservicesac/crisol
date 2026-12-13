use std::collections::HashMap;

use crisol_core::{BoxFuture, FieldDefinition, FieldKind, FieldValues, Value};

use super::ReadExecutor;
use crate::{Environment, ModelSchema, OrmError};

pub(crate) struct CopyExecutor;

impl CopyExecutor {
    pub(crate) fn copy<'a>(
        environment: &'a mut Environment,
        model: &'a str,
        ids: &'a [i64],
        default: &'a FieldValues,
    ) -> BoxFuture<'a, Result<Vec<i64>, OrmError>> {
        Box::pin(async move {
            if ids.is_empty() {
                return Ok(Vec::new());
            }
            let registry = environment.registry().clone();
            let schema = registry.model(model)?;
            let copied = Self::copied_fields(environment, schema)?;
            let names: Vec<&str> = copied.iter().map(|field| field.name.as_str()).collect();
            let rows = ReadExecutor::read(environment, model, ids, &names).await?;
            let mut by_id: HashMap<i64, FieldValues> = rows
                .into_iter()
                .filter_map(|row| Some((row.get(ModelSchema::ID)?.as_integer()?, row)))
                .collect();
            let mut created = Vec::with_capacity(ids.len());
            for id in ids {
                let Some(row) = by_id.remove(id) else {
                    continue;
                };
                let mut values = FieldValues::new();
                for field in copied.iter().filter(|field| !Self::is_children(field)) {
                    if let Some(value) = row.get(&field.name) {
                        values.insert(&field.name, value.clone());
                    }
                }
                for (field_name, value) in default.iter() {
                    values.insert(field_name, value.clone());
                }
                let new_id = environment.create(model, vec![values]).await?.ids()[0];
                for field in copied.iter().filter(|field| Self::is_children(field)) {
                    if default.contains(&field.name) {
                        continue;
                    }
                    let (FieldKind::One2many { comodel, inverse }, Some(Value::Ids(children))) =
                        (&field.kind, row.get(&field.name))
                    else {
                        continue;
                    };
                    let parent = FieldValues::new().with(inverse, new_id);
                    Self::copy(environment, comodel, children, &parent).await?;
                }
                created.push(new_id);
            }
            Ok(created)
        })
    }

    fn is_children(field: &FieldDefinition) -> bool {
        matches!(field.kind, FieldKind::One2many { .. })
    }

    fn copied_fields(
        environment: &Environment,
        schema: &ModelSchema,
    ) -> Result<Vec<FieldDefinition>, OrmError> {
        let registry = environment.registry();
        let links: Vec<&str> = schema
            .delegations
            .iter()
            .map(|delegation| delegation.link_field.as_str())
            .collect();
        let mut copied = Vec::new();
        for field in schema.fields() {
            if ModelSchema::is_magic(&field.name)
                || field.name == ModelSchema::PARENT_PATH
                || links.contains(&field.name.as_str())
            {
                continue;
            }
            let copies = match field
                .related
                .as_ref()
                .and_then(|related| related.delegated_through.as_ref())
            {
                Some(link) => {
                    let parent_model = schema
                        .delegations
                        .iter()
                        .find(|delegation| &delegation.link_field == link)
                        .map(|delegation| delegation.parent_model.as_str());
                    match parent_model {
                        Some(parent_model) => registry
                            .model(parent_model)?
                            .field(&field.name)
                            .is_ok_and(|parent| parent.is_copied() && !Self::is_children(parent)),
                        None => false,
                    }
                }
                None => field.is_copied(),
            };
            if copies {
                copied.push(field.clone());
            }
        }
        Ok(copied)
    }
}
