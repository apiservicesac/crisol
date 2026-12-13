use std::collections::BTreeMap;

use crisol_core::{CrisolError, FieldDefinition, FieldKind, FieldPath};

use crate::registry::ModelSchema;

pub(crate) struct RelatedResolver;

impl RelatedResolver {
    pub(crate) const MAX_EXPANSIONS: usize = 32;

    pub(crate) fn resolve(models: &mut BTreeMap<String, ModelSchema>) -> Result<(), CrisolError> {
        let mut resolved = Vec::new();
        for schema in models.values() {
            for field in schema
                .fields()
                .iter()
                .filter(|field| field.related.is_some())
            {
                resolved.push((
                    schema.name.clone(),
                    Self::resolve_field(models, schema, field)?,
                ));
            }
        }
        for (model, field) in resolved {
            if let Some(schema) = models.get_mut(&model) {
                schema.put_field(field);
            }
        }
        Ok(())
    }

    fn resolve_field(
        models: &BTreeMap<String, ModelSchema>,
        schema: &ModelSchema,
        field: &FieldDefinition,
    ) -> Result<FieldDefinition, CrisolError> {
        let invalid = |reason: String| {
            CrisolError::InvalidDefinition(format!("{}.{}: {reason}", schema.name, field.name))
        };
        let Some(related) = &field.related else {
            return Ok(field.clone());
        };
        if !related.path.is_nested() {
            return Err(invalid(format!(
                "related path `{}` needs a many2one and a field",
                related.path
            )));
        }
        let path = Self::expand(models, schema, &related.path).map_err(invalid)?;
        let target = Self::target(models, schema, &path).map_err(invalid)?;
        if target.kind.type_name() != field.kind.type_name()
            || target.kind.comodel() != field.kind.comodel()
        {
            return Err(invalid(format!(
                "declared as {} but `{}` is {}",
                field.kind.type_name(),
                path,
                target.kind.type_name()
            )));
        }
        if related.stored && (!target.kind.has_column() || target.is_computed_on_read()) {
            return Err(invalid(format!(
                "a stored related field cannot copy the {} `{}`",
                target.kind.type_name(),
                path
            )));
        }
        let mut resolved = field.clone();
        resolved.kind = target.kind.clone();
        resolved.translation = target.translation;
        resolved.selection_method = target.selection_method.clone();
        if let Some(resolved_related) = &mut resolved.related {
            resolved_related.path = path;
            if resolved_related.write_target(&field.name).is_none() {
                resolved.readonly = true;
            }
        }
        Ok(resolved)
    }

    fn expand(
        models: &BTreeMap<String, ModelSchema>,
        schema: &ModelSchema,
        path: &FieldPath,
    ) -> Result<FieldPath, String> {
        let mut pending = path.clone();
        let mut expanded: Option<FieldPath> = None;
        let mut expansions = 0;
        let mut current = schema;
        loop {
            let hop = current
                .field(pending.first())
                .map_err(|error| error.to_string())?;
            if let Some(inner) = hop.related.as_ref().filter(|inner| !inner.stored) {
                expansions += 1;
                if expansions > Self::MAX_EXPANSIONS {
                    return Err(format!("related path `{}` loops", path));
                }
                pending = pending.replacing_first(&inner.path);
                continue;
            }
            let walked = expanded.map_or_else(
                || FieldPath::new(&hop.name),
                |expanded| expanded.then(&hop.name),
            );
            let Some(rest) = pending.after_first() else {
                return Ok(walked);
            };
            current = Self::next_model(models, current, hop)?;
            pending = rest;
            expanded = Some(walked);
        }
    }

    fn target<'a>(
        models: &'a BTreeMap<String, ModelSchema>,
        schema: &'a ModelSchema,
        path: &FieldPath,
    ) -> Result<&'a FieldDefinition, String> {
        let mut current = schema;
        for hop in path.links() {
            let field = current.field(hop).map_err(|error| error.to_string())?;
            current = Self::next_model(models, current, field)?;
        }
        current
            .field(path.last())
            .map_err(|error| error.to_string())
    }

    fn next_model<'a>(
        models: &'a BTreeMap<String, ModelSchema>,
        current: &ModelSchema,
        hop: &FieldDefinition,
    ) -> Result<&'a ModelSchema, String> {
        let FieldKind::Many2one { comodel, .. } = &hop.kind else {
            return Err(format!(
                "`{}.{}` in a related path must be a many2one",
                current.name, hop.name
            ));
        };
        models
            .get(comodel)
            .ok_or_else(|| format!("unknown comodel `{comodel}`"))
    }
}
