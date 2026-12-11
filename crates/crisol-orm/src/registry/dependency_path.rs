use std::collections::BTreeMap;

use crisol_core::{CrisolError, FieldDefinition, FieldKind, RelatedField};

use super::ModelSchema;

/// A dependency of a computed field on a field of a linked record,
/// `"parent_id.lang"`: every hop but the last is a many2one. It is read like
/// a non-stored related field and triggers recomputation when its first
/// many2one changes (Odoo's `@api.depends('parent_id')` reading
/// `partner.parent_id.lang`).
pub(crate) struct DependencyPath;

impl DependencyPath {
    pub(crate) const SEPARATOR: char = '.';

    /// The field of the record the dependency starts from.
    pub(crate) fn first_hop(dependency: &str) -> &str {
        dependency
            .split(Self::SEPARATOR)
            .next()
            .unwrap_or(dependency)
    }

    /// A field definition reading the dependency: the field itself, or a
    /// related field named after the path.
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
