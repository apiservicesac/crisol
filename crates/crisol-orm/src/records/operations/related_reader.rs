use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};

use crisol_core::{CrisolError, FieldDefinition, FieldValues, RelatedField, Value};

use super::ReadExecutor;
use crate::records::LinkedValues;
use crate::{Environment, ModelSchema, OrmError};

pub(crate) struct RelatedReader;

impl RelatedReader {
    pub(crate) async fn read_related(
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
            let targets = LinkedValues::targets(records.values(), link);
            let remainders: Vec<FieldDefinition> = group
                .iter()
                .map(|field| Self::remainder(environment, comodel, field))
                .collect::<Result<_, _>>()?;
            let mut unique: Vec<Cow<'_, FieldDefinition>> = Vec::with_capacity(remainders.len());
            for remainder in &remainders {
                if !unique.iter().any(|known| known.name == remainder.name) {
                    unique.push(Cow::Borrowed(remainder));
                }
            }
            let linked = if targets.is_empty() {
                HashMap::new()
            } else {
                Box::pin(ReadExecutor::read_fields(
                    environment,
                    comodel,
                    &targets,
                    unique,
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

    fn remainder(
        environment: &Environment,
        comodel: &str,
        field: &FieldDefinition,
    ) -> Result<FieldDefinition, OrmError> {
        let rest = field
            .related
            .as_ref()
            .and_then(|related| related.path.after_first())
            .ok_or_else(|| {
                CrisolError::Internal(format!("`{}` follows no related path", field.name))
            })?;
        if !rest.is_nested() {
            return Ok(environment
                .registry()
                .model(comodel)?
                .field(rest.as_str())?
                .clone());
        }
        let mut remainder = field.clone();
        remainder.name = rest.to_string();
        remainder.related = Some(RelatedField {
            path: rest,
            stored: false,
            delegated_through: None,
        });
        Ok(remainder)
    }
}
