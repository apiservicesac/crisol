use std::collections::BTreeMap;

use crisol_core::{CrisolError, FieldDefinition, FieldKind};

use super::{ConstraintRegistration, ExtensionRegistration, ModelSchema};

/// Resolves Odoo-style inheritance: applies the modules' extensions, gives
/// every model the fields of the abstract models it inherits (mixins), adds
/// the registered constraints and settles each model's record name.
pub(crate) struct ModelResolver {
    pub(crate) models: BTreeMap<String, ModelSchema>,
    pub(crate) abstract_models: BTreeMap<String, ModelSchema>,
}

impl ModelResolver {
    pub(crate) fn apply_extensions(
        &mut self,
        extensions: Vec<ExtensionRegistration>,
    ) -> Result<(), CrisolError> {
        for ExtensionRegistration { module, extension } in extensions {
            let schema = match self.models.get_mut(&extension.model) {
                Some(schema) => schema,
                None => self
                    .abstract_models
                    .get_mut(&extension.model)
                    .ok_or_else(|| CrisolError::UnknownModel(extension.model.clone()))?,
            };
            for abstract_model in extension.inherit {
                if !schema.inherit.contains(&abstract_model) {
                    schema.inherit.push(abstract_model);
                }
            }
            if !schema.modules.contains(&module) {
                schema.modules.push(module.clone());
            }
            for field in extension.fields {
                schema.add_field_module(&field.name, &module);
                schema.put_field(field);
            }
            for (field_name, sequence) in extension.tracking {
                let mut field = schema.field(&field_name)?.clone();
                field.tracking = Some(sequence);
                schema.put_field(field);
            }
            schema.constraints.extend(extension.constraints);
            schema.checks.extend(extension.checks);
            schema.onchanges.extend(extension.onchanges);
        }
        Ok(())
    }

    /// Gives every model the fields of the abstract models it inherits
    /// (those they inherit first), keeping the fields it declares itself,
    /// and lists them all in its `inherit`.
    pub(crate) fn apply_mixins(&mut self) -> Result<(), CrisolError> {
        let names: Vec<String> = self.abstract_models.keys().cloned().collect();
        for name in &names {
            let resolved = self.resolve_mixin(name, &mut Vec::new())?;
            if let Some(schema) = self.abstract_models.get_mut(name) {
                *schema = resolved;
            }
        }
        for schema in self.models.values_mut() {
            let mut inherit = Vec::new();
            for mixin_name in schema.inherit.clone() {
                let mixin = self
                    .abstract_models
                    .get(&mixin_name)
                    .ok_or_else(|| Self::unknown_mixin(&schema.name, &mixin_name))?;
                Self::take_mixin(schema, mixin);
                for name in mixin.inherit.iter().chain(std::iter::once(&mixin.name)) {
                    if !inherit.contains(name) {
                        inherit.push(name.clone());
                    }
                }
            }
            schema.inherit = inherit;
        }
        Ok(())
    }

    /// An abstract model with the fields of the abstract models it inherits.
    fn resolve_mixin(
        &self,
        name: &str,
        visiting: &mut Vec<String>,
    ) -> Result<ModelSchema, CrisolError> {
        if visiting.iter().any(|visited| visited == name) {
            return Err(CrisolError::InvalidDefinition(format!(
                "abstract model `{name}` inherits itself"
            )));
        }
        visiting.push(name.to_owned());
        let mut schema = self
            .abstract_models
            .get(name)
            .cloned()
            .ok_or_else(|| CrisolError::UnknownModel(name.to_owned()))?;
        let mut inherit = Vec::new();
        for parent_name in schema.inherit.clone() {
            if !self.abstract_models.contains_key(&parent_name) {
                return Err(Self::unknown_mixin(name, &parent_name));
            }
            let parent = self.resolve_mixin(&parent_name, visiting)?;
            Self::take_mixin(&mut schema, &parent);
            for inherited in parent.inherit.iter().chain(std::iter::once(&parent.name)) {
                if !inherit.contains(inherited) {
                    inherit.push(inherited.clone());
                }
            }
        }
        schema.inherit = inherit;
        visiting.pop();
        Ok(schema)
    }

    /// Adds the mixin's fields the model lacks, owned by the modules that
    /// declared them on the mixin.
    fn take_mixin(schema: &mut ModelSchema, mixin: &ModelSchema) {
        for field in mixin.fields() {
            if schema.has_field(&field.name) {
                continue;
            }
            schema.put_field(field.clone());
            for module in mixin.field_modules(&field.name) {
                schema.add_field_module(&field.name, module);
            }
        }
        for module in &mixin.modules {
            if !schema.modules.contains(module) {
                schema.modules.push(module.clone());
            }
        }
    }

    fn unknown_mixin(model: &str, mixin: &str) -> CrisolError {
        CrisolError::InvalidDefinition(format!(
            "{model}: `{mixin}` is not an abstract model it can inherit"
        ))
    }

    pub(crate) fn apply_constraints(
        &mut self,
        constraints: Vec<ConstraintRegistration>,
    ) -> Result<(), CrisolError> {
        for ConstraintRegistration { model, constraint } in constraints {
            self.models
                .get_mut(&model)
                .ok_or(CrisolError::UnknownModel(model))?
                .constraints
                .push(constraint);
        }
        Ok(())
    }

    /// A monetary field without a `currency_field` takes the model's
    /// `currency_id` when it has that many2one (Odoo's `get_currency_field`);
    /// one with `digits` is an exact decimal (a rate), not an amount.
    pub(crate) fn resolve_currency_fields(models: &mut BTreeMap<String, ModelSchema>) {
        for schema in models.values_mut() {
            let has_currency = schema
                .field(ModelSchema::CURRENCY_FIELD)
                .is_ok_and(|field| matches!(field.kind, FieldKind::Many2one { .. }));
            if !has_currency {
                continue;
            }
            let monetary: Vec<FieldDefinition> = schema
                .fields()
                .iter()
                .filter(|field| {
                    matches!(field.kind, FieldKind::Monetary)
                        && field.currency_field.is_none()
                        && field.digits.is_none()
                })
                .cloned()
                .collect();
            for mut field in monetary {
                field.currency_field = Some(ModelSchema::CURRENCY_FIELD.to_owned());
                schema.put_field(field);
            }
        }
    }

    /// A model's `rec_name` is a single-valued field; without one, `name`
    /// when it has that field.
    pub(crate) fn resolve_record_names(
        models: &mut BTreeMap<String, ModelSchema>,
    ) -> Result<(), CrisolError> {
        for schema in models.values_mut() {
            match &schema.rec_name {
                Some(rec_name) => {
                    let field = schema.field(rec_name)?;
                    if !field.kind.has_column() {
                        return Err(CrisolError::InvalidDefinition(format!(
                            "{}: rec_name `{rec_name}` must be a single-valued field",
                            schema.name
                        )));
                    }
                }
                None if schema.has_field(ModelSchema::NAME) => {
                    schema.rec_name = Some(ModelSchema::NAME.to_owned());
                }
                None => {}
            }
        }
        Ok(())
    }
}
