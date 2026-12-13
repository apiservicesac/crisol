use std::collections::BTreeMap;

use crisol_core::{CrisolError, FieldKind};

use crate::registry::{ConstraintRegistration, ExtensionRegistration, ModelSchema};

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
            for abstract_model in &extension.inherit {
                schema.add_inherit(abstract_model);
            }
            schema.add_module(&module);
            if let Some(owner) = extension.owner {
                schema.owner = Some(owner);
            }
            if let Some(company) = extension.company {
                schema.company = Some(company);
            }
            for field in extension.fields {
                schema.add_field_module(&field.name, &module);
                schema.put_field(field);
            }
            for (field_name, sequence) in extension.tracking {
                schema.field_mut(&field_name)?.tracking = Some(sequence);
            }
            schema.constraints.extend(extension.constraints);
            schema.checks.extend(extension.checks);
            schema.onchanges.extend(extension.onchanges);
        }
        Ok(())
    }

    pub(crate) fn apply_mixins(&mut self) -> Result<(), CrisolError> {
        let names: Vec<String> = self.abstract_models.keys().cloned().collect();
        for name in &names {
            let resolved = self.resolve_mixin(name, &mut Vec::new())?;
            if let Some(schema) = self.abstract_models.get_mut(name) {
                *schema = resolved;
            }
        }
        for schema in self.models.values_mut() {
            for mixin_name in std::mem::take(&mut schema.inherit) {
                let mixin = self
                    .abstract_models
                    .get(&mixin_name)
                    .ok_or_else(|| Self::unknown_mixin(&schema.name, &mixin_name))?;
                Self::take_mixin(schema, mixin);
                for name in mixin.inherit.iter().chain(std::iter::once(&mixin.name)) {
                    schema.add_inherit(name);
                }
            }
        }
        Ok(())
    }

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
        for parent_name in std::mem::take(&mut schema.inherit) {
            if !self.abstract_models.contains_key(&parent_name) {
                return Err(Self::unknown_mixin(name, &parent_name));
            }
            let parent = self.resolve_mixin(&parent_name, visiting)?;
            Self::take_mixin(&mut schema, &parent);
            for inherited in parent.inherit.iter().chain(std::iter::once(&parent.name)) {
                schema.add_inherit(inherited);
            }
        }
        visiting.pop();
        Ok(schema)
    }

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
            schema.add_module(module);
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

    pub(crate) fn resolve_currency_fields(models: &mut BTreeMap<String, ModelSchema>) {
        for schema in models.values_mut() {
            let has_currency = schema
                .field(ModelSchema::CURRENCY_FIELD)
                .is_ok_and(|field| matches!(field.kind, FieldKind::Many2one { .. }));
            if !has_currency {
                continue;
            }
            for field in schema.fields_mut().filter(|field| {
                matches!(field.kind, FieldKind::Monetary)
                    && field.currency_field.is_none()
                    && field.digits.is_none()
            }) {
                field.currency_field = Some(ModelSchema::CURRENCY_FIELD.to_owned());
            }
        }
    }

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
