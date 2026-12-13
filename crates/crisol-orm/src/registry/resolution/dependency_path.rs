use std::collections::BTreeMap;

use crisol_core::{CrisolError, FieldDefinition, FieldKind, FieldPath, RelatedField};

use crate::registry::ModelSchema;

pub(crate) struct DependencyPath;

impl DependencyPath {
    pub(crate) fn definition(
        models: &BTreeMap<String, ModelSchema>,
        schema: &ModelSchema,
        dependency: &FieldPath,
    ) -> Result<FieldDefinition, CrisolError> {
        if !dependency.is_nested() {
            return Ok(schema.field(dependency.as_str())?.clone());
        }
        let mut current = schema;
        for link in dependency.links() {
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
        let target = current.field(dependency.last())?;
        let mut definition = FieldDefinition::new(dependency.as_str(), target.kind.clone());
        definition.translation = target.translation;
        definition.related = Some(RelatedField::new(dependency.as_str()));
        Ok(definition)
    }
}
