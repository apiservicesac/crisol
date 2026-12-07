use std::collections::{BTreeMap, BTreeSet};

use crisol_core::{CrisolError, FieldDefinition, FieldIndex, FieldKind, RelatedField};

use super::ModelSchema;

/// Gives every model with `inherits` the fields of its parents, as delegated
/// related fields over the link. Parents are expanded first, so a chain
/// (`C` inherits `B` inherits `A`) shows `A`'s fields on `C`; fields that
/// modules add to a parent, such as localization fields, are included. The
/// model's own fields win over the parent's.
pub(crate) struct DelegationResolver;

impl DelegationResolver {
    pub(crate) fn resolve(models: &mut BTreeMap<String, ModelSchema>) -> Result<(), CrisolError> {
        let mut expanded: BTreeSet<String> = models
            .values()
            .filter(|schema| schema.delegations.is_empty())
            .map(|schema| schema.name.clone())
            .collect();
        while expanded.len() < models.len() {
            let ready: Vec<String> = models
                .values()
                .filter(|schema| !expanded.contains(&schema.name))
                .filter(|schema| {
                    schema
                        .delegations
                        .iter()
                        .all(|delegation| expanded.contains(&delegation.parent_model))
                })
                .map(|schema| schema.name.clone())
                .collect();
            if ready.is_empty() {
                let pending: Vec<&String> = models
                    .keys()
                    .filter(|name| !expanded.contains(*name))
                    .collect();
                return Err(CrisolError::InvalidDefinition(format!(
                    "delegation inheritance is circular or has an unknown parent among {pending:?}"
                )));
            }
            for name in ready {
                Self::expand(models, &name)?;
                expanded.insert(name);
            }
        }
        Ok(())
    }

    fn expand(models: &mut BTreeMap<String, ModelSchema>, name: &str) -> Result<(), CrisolError> {
        let Some(schema) = models.get(name) else {
            return Ok(());
        };
        let mut added = Vec::new();
        for delegation in &schema.delegations {
            let link = schema.field(&delegation.link_field)?;
            if !matches!(&link.kind, FieldKind::Many2one { comodel, .. } if comodel == &delegation.parent_model)
            {
                return Err(CrisolError::InvalidDefinition(format!(
                    "{name}.{}: the delegation link must be a many2one to `{}`",
                    delegation.link_field, delegation.parent_model
                )));
            }
            let parent = models
                .get(&delegation.parent_model)
                .ok_or_else(|| CrisolError::UnknownModel(delegation.parent_model.clone()))?;
            for field in parent.fields() {
                let taken = schema.has_field(&field.name)
                    || added
                        .iter()
                        .any(|(known, _): &(FieldDefinition, Vec<String>)| {
                            known.name == field.name
                        });
                if ModelSchema::is_magic(&field.name) || taken {
                    continue;
                }
                let mut delegated = field.clone();
                delegated.related =
                    Some(RelatedField::delegated(&delegation.link_field, &field.name));
                delegated.readonly =
                    field.readonly || !field.accepts_writes() || field.resized_from.is_some();
                delegated.computation = None;
                delegated.resized_from = None;
                delegated.default = None;
                delegated.dynamic_default = None;
                delegated.index = FieldIndex::None;
                added.push((delegated, parent.field_modules(&field.name).to_vec()));
            }
        }
        if let Some(schema) = models.get_mut(name) {
            for (field, modules) in added {
                for module in &modules {
                    schema.add_field_module(&field.name, module);
                }
                schema.put_field(field);
            }
        }
        Ok(())
    }
}
