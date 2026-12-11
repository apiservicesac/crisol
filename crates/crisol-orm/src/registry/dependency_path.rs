use std::collections::BTreeMap;

use crisol_core::{CrisolError, FieldDefinition, FieldKind, RelatedField};

use super::ModelSchema;

pub(crate) struct DependencyPath;

impl DependencyPath {
    pub(crate) const SEPARATOR: char = '.';

    pub(crate) fn first_hop(dependency: &str) -> &str {
        dependency
            .split(Self::SEPARATOR)
            .next()
            .unwrap_or(dependency)
    }

    pub(crate) fn definition(
        models: &BTreeMap<String, ModelSchema>,
        schema: &ModelSchema,
        dependency: &str,
    ) -> Result<FieldDefinition, CrisolError> {
        let hops: Vec<&str> = dependency.split(Self::SEPARATOR).collect();
        let Some((last, links)) = hops.split_last() else {
            return Err(CrisolError::UnknownField {
                model: schema.name.clone(),
                field: dependency.to_owned(),
            });
        };
        if links.is_empty() {
            return Ok(schema.field(last)?.clone());
        }
        let mut current = schema;
        for link in links {
            let FieldKind::Many2one { comodel, .. } = &current.field(link)?.kind else {
                return Err(CrisolError::InvalidDefinition(format!(
                    "{}: the dependency `{dependency}` goes through `{link}`, which is not a many2one",
                    schema.name
                )));
            };
            current = models
                .get(comodel)
                .ok_or_else(|| CrisolError::UnknownModel(comodel.clone()))?;
        }
        let target = current.field(last)?;
        let mut definition = FieldDefinition::new(dependency, target.kind.clone());
        definition.translation = target.translation;
        definition.related = Some(RelatedField::new(dependency));
        Ok(definition)
    }
}
