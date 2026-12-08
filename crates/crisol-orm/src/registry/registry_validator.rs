use std::collections::{BTreeMap, HashMap};

use crisol_core::{ComputeSource, CrisolError, FieldComputation, FieldKind, InverseSource};

use super::{DependencyPath, ModelSchema};
use crate::{FieldAttachments, MethodChain};

/// The checks a registry passes before it is used: relations point to
/// models that exist, constraints, hierarchies, record references, resized
/// images and settings name fields that fit, and the methods fields and
/// onchanges name exist.
pub(crate) struct RegistryValidator;

impl RegistryValidator {
    /// Everything but relations (checked before related fields resolve)
    /// and methods (checked once the method chains are built).
    pub(crate) fn validate_models(
        models: &BTreeMap<String, ModelSchema>,
    ) -> Result<(), CrisolError> {
        Self::validate_constraints(models)?;
        Self::validate_hierarchies(models)?;
        Self::validate_model_references(models)?;
        Self::validate_resized_images(models)?;
        Self::validate_settings_parameters(models)?;
        Self::validate_numeric_attributes(models)?;
        FieldAttachments::validate(models)
    }

    /// Computers, inverses and onchanges given as method names name methods
    /// of their model.
    pub(crate) fn validate_methods(
        models: &BTreeMap<String, ModelSchema>,
        methods: &HashMap<(String, String), MethodChain>,
    ) -> Result<(), CrisolError> {
        Self::validate_compute_methods(models, methods)?;
        Self::validate_onchange_methods(models, methods)
    }

    pub(crate) fn validate_relations(
        models: &BTreeMap<String, ModelSchema>,
    ) -> Result<(), CrisolError> {
        for schema in models.values() {
            for field in schema
                .fields()
                .iter()
                .filter(|field| field.related.is_none())
            {
                let invalid = |reason: String| {
                    CrisolError::InvalidDefinition(format!(
                        "{}.{}: {reason}",
                        schema.name, field.name
                    ))
                };
                if let Some(comodel) = field.kind.comodel() {
                    let target = models
                        .get(comodel)
                        .ok_or_else(|| invalid(format!("unknown comodel `{comodel}`")))?;
                    if let FieldKind::One2many { inverse, .. } = &field.kind {
                        let inverse_field = target
                            .field(inverse)
                            .map_err(|error| invalid(error.to_string()))?;
                        if inverse_field.kind.comodel() != Some(schema.name.as_str()) {
                            return Err(invalid(format!(
                                "inverse `{inverse}` must be a many2one to `{}`",
                                schema.name
                            )));
                        }
                    }
                }
                if field.translation.is_translated() {
                    if !matches!(
                        field.kind,
                        FieldKind::Char | FieldKind::Text | FieldKind::Html
                    ) {
                        return Err(invalid(
                            "only char, text and html fields can be translated".to_owned(),
                        ));
                    }
                    if field.is_computed() {
                        return Err(invalid("computed fields cannot be translated".to_owned()));
                    }
                }
                if let Some(FieldComputation::SameRecord { depends, .. }) = &field.computation {
                    for depend in depends {
                        DependencyPath::definition(models, schema, depend)
                            .map_err(|error| invalid(error.to_string()))?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Computers and inverses given as method names must name methods of
    /// their model.
    fn validate_compute_methods(
        models: &BTreeMap<String, ModelSchema>,
        methods: &HashMap<(String, String), MethodChain>,
    ) -> Result<(), CrisolError> {
        for schema in models.values() {
            for field in schema.fields() {
                let Some(FieldComputation::SameRecord {
                    computer, inverse, ..
                }) = &field.computation
                else {
                    continue;
                };
                let compute_method = match computer {
                    ComputeSource::Method(method) => Some(method),
                    ComputeSource::Function(_) => None,
                };
                let inverse_method = match inverse {
                    Some(InverseSource::Method(method)) => Some(method),
                    _ => None,
                };
                for method in compute_method.into_iter().chain(inverse_method) {
                    if !methods.contains_key(&(schema.name.clone(), method.clone())) {
                        return Err(CrisolError::InvalidDefinition(format!(
                            "{}.{}: the method `{method}` it is computed or inverted by does not exist",
                            schema.name, field.name
                        )));
                    }
                }
            }
        }
        Ok(())
    }

    /// Onchange methods name fields and a method of their model.
    fn validate_onchange_methods(
        models: &BTreeMap<String, ModelSchema>,
        methods: &HashMap<(String, String), MethodChain>,
    ) -> Result<(), CrisolError> {
        for schema in models.values() {
            for onchange in &schema.onchanges {
                for field_name in &onchange.fields {
                    schema.field(field_name)?;
                }
                if !methods.contains_key(&(schema.name.clone(), onchange.method.clone())) {
                    return Err(CrisolError::InvalidDefinition(format!(
                        "{}: the onchange method `{}` does not exist",
                        schema.name, onchange.method
                    )));
                }
            }
        }
        Ok(())
    }

    fn validate_constraints(models: &BTreeMap<String, ModelSchema>) -> Result<(), CrisolError> {
        for schema in models.values() {
            for constraint in &schema.constraints {
                if constraint.fields.is_empty() {
                    return Err(CrisolError::InvalidDefinition(format!(
                        "{}: constraint `{}` needs at least one field",
                        schema.name, constraint.name
                    )));
                }
                for field_name in &constraint.fields {
                    schema.field(field_name).map_err(|error| {
                        CrisolError::InvalidDefinition(format!(
                            "{}: constraint `{}`: {error}",
                            schema.name, constraint.name
                        ))
                    })?;
                }
            }
        }
        Ok(())
    }

    /// `parent_store` needs a stored many2one to the model itself.
    fn validate_hierarchies(models: &BTreeMap<String, ModelSchema>) -> Result<(), CrisolError> {
        for schema in models.values() {
            let Some(parent_name) = &schema.parent_store else {
                continue;
            };
            let parent = schema.field(parent_name)?;
            let points_to_itself = matches!(&parent.kind, FieldKind::Many2one { comodel, .. } if comodel == &schema.name);
            if !points_to_itself || !parent.has_column() {
                return Err(CrisolError::InvalidDefinition(format!(
                    "{}: parent_store needs `{parent_name}` to be a stored many2one to `{}`",
                    schema.name, schema.name
                )));
            }
        }
        Ok(())
    }

    /// A record reference is an integer whose `model_field` is a char field
    /// of the same model.
    fn validate_model_references(
        models: &BTreeMap<String, ModelSchema>,
    ) -> Result<(), CrisolError> {
        for schema in models.values() {
            for field in schema.fields() {
                let Some(model_field) =
                    field.model_field.as_ref().filter(|_| !field.is_delegated())
                else {
                    continue;
                };
                let names_a_model = schema
                    .field(model_field)
                    .is_ok_and(|named| matches!(named.kind, FieldKind::Char) && named.has_column());
                if !matches!(field.kind, FieldKind::Integer)
                    || !field.has_column()
                    || !names_a_model
                {
                    return Err(CrisolError::InvalidDefinition(format!(
                        "{}.{}: a record reference is a stored integer whose `model_field` `{model_field}` is a stored char field",
                        schema.name, field.name
                    )));
                }
            }
        }
        Ok(())
    }

    /// A resized image copies an image field of its own model that is not a
    /// resized copy itself.
    fn validate_resized_images(models: &BTreeMap<String, ModelSchema>) -> Result<(), CrisolError> {
        for schema in models.values() {
            for field in schema.fields() {
                let Some(source_name) = &field.resized_from else {
                    continue;
                };
                let source_is_image = schema.field(source_name).is_ok_and(|source| {
                    matches!(source.kind, FieldKind::Image { .. })
                        && source.resized_from.is_none()
                        && source.related.is_none()
                });
                if !matches!(field.kind, FieldKind::Image { .. }) || !source_is_image {
                    return Err(CrisolError::InvalidDefinition(format!(
                        "{}.{}: a resized image needs `{source_name}` to be an image field of the same model",
                        schema.name, field.name
                    )));
                }
            }
        }
        Ok(())
    }

    /// `digits` only fit float and monetary fields, and a monetary field's
    /// `currency_field` names a many2one of its model.
    fn validate_numeric_attributes(
        models: &BTreeMap<String, ModelSchema>,
    ) -> Result<(), CrisolError> {
        for schema in models.values() {
            for field in schema.fields() {
                let invalid = |reason: &str| {
                    Err(CrisolError::InvalidDefinition(format!(
                        "{}.{}: {reason}",
                        schema.name, field.name
                    )))
                };
                if field.digits.is_some()
                    && !matches!(field.kind, FieldKind::Float | FieldKind::Monetary)
                {
                    return invalid("`digits` needs a float or monetary field");
                }
                let Some(currency_field) = &field.currency_field else {
                    continue;
                };
                if !matches!(field.kind, FieldKind::Monetary) {
                    return invalid("`currency_field` needs a monetary field");
                }
                if field.digits.is_some() {
                    return invalid("an amount takes its decimals from its currency, not `digits`");
                }
                let names_a_currency = schema
                    .field(currency_field)
                    .is_ok_and(|currency| matches!(currency.kind, FieldKind::Many2one { .. }));
                if !names_a_currency {
                    return invalid(&format!(
                        "`currency_field` `{currency_field}` is not a many2one"
                    ));
                }
            }
        }
        Ok(())
    }

    /// `group` and `implied_group` only make sense on boolean and selection
    /// fields (Odoo's `_valid_field_parameter`).
    fn validate_settings_parameters(
        models: &BTreeMap<String, ModelSchema>,
    ) -> Result<(), CrisolError> {
        for schema in models.values() {
            for field in schema.fields() {
                let names_groups =
                    field.settings.group.is_some() || field.settings.implied_group.is_some();
                if names_groups
                    && !matches!(field.kind, FieldKind::Boolean | FieldKind::Selection(_))
                {
                    return Err(CrisolError::InvalidDefinition(format!(
                        "{}.{}: `group` and `implied_group` need a boolean or selection field",
                        schema.name, field.name
                    )));
                }
            }
        }
        Ok(())
    }
}
