use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use crisol_core::{ComputeSource, CrisolError, FieldComputation, FieldKind, InverseSource};

use crate::registry::{ComputeOrder, DependencyPath, ModelSchema};
use crate::sql::SqlIdentifier;
use crate::{FieldAttachments, MethodChain};

pub(crate) struct RegistryValidator;

impl RegistryValidator {
    pub(crate) fn validate_models(
        models: &BTreeMap<String, ModelSchema>,
    ) -> Result<(), CrisolError> {
        Self::validate_orders(models)?;
        Self::validate_constraints(models)?;
        Self::validate_hierarchies(models)?;
        Self::validate_identifiers(models)?;
        Self::validate_ownership(models)?;
        Self::validate_compute_order(models)?;
        Self::validate_model_references(models)?;
        Self::validate_resized_images(models)?;
        Self::validate_settings_parameters(models)?;
        Self::validate_numeric_attributes(models)?;
        FieldAttachments::validate(models)
    }

    pub(crate) fn validate_methods(
        models: &BTreeMap<String, ModelSchema>,
        methods: &HashMap<String, HashMap<String, Arc<MethodChain>>>,
    ) -> Result<(), CrisolError> {
        Self::validate_compute_methods(models, methods)?;
        Self::validate_onchange_methods(models, methods)
    }

    fn has_method(
        methods: &HashMap<String, HashMap<String, Arc<MethodChain>>>,
        model: &str,
        method: &str,
    ) -> bool {
        methods
            .get(model)
            .is_some_and(|model_methods| model_methods.contains_key(method))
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

    fn validate_compute_methods(
        models: &BTreeMap<String, ModelSchema>,
        methods: &HashMap<String, HashMap<String, Arc<MethodChain>>>,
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
                    if !Self::has_method(methods, &schema.name, method) {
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

    fn validate_onchange_methods(
        models: &BTreeMap<String, ModelSchema>,
        methods: &HashMap<String, HashMap<String, Arc<MethodChain>>>,
    ) -> Result<(), CrisolError> {
        for schema in models.values() {
            for onchange in &schema.onchanges {
                for field_name in &onchange.fields {
                    schema.field(field_name)?;
                }
                if !Self::has_method(methods, &schema.name, &onchange.method) {
                    return Err(CrisolError::InvalidDefinition(format!(
                        "{}: the onchange method `{}` does not exist",
                        schema.name, onchange.method
                    )));
                }
            }
        }
        Ok(())
    }

    fn validate_orders(models: &BTreeMap<String, ModelSchema>) -> Result<(), CrisolError> {
        for schema in models.values() {
            for term in schema.order.terms() {
                let sortable = schema
                    .field(&term.field_name)
                    .is_ok_and(|field| field.has_column() || field.is_related_through_path());
                if !sortable {
                    return Err(CrisolError::InvalidDefinition(format!(
                        "{}: records cannot be ordered by `{}`, which is not a stored field",
                        schema.name, term.field_name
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

    fn validate_identifiers(models: &BTreeMap<String, ModelSchema>) -> Result<(), CrisolError> {
        for schema in models.values() {
            SqlIdentifier::quote(&schema.table)?;
            for field in schema.fields().iter().filter(|field| field.has_column()) {
                SqlIdentifier::quote(&field.name).map_err(|error| {
                    CrisolError::InvalidDefinition(format!("{}: {error}", schema.name))
                })?;
            }
        }
        Ok(())
    }

    fn validate_compute_order(models: &BTreeMap<String, ModelSchema>) -> Result<(), CrisolError> {
        for schema in models.values() {
            ComputeOrder::check(&schema.name, schema.stored_same_record_fields())?;
            ComputeOrder::check(
                &schema.name,
                schema
                    .fields()
                    .iter()
                    .filter(|field| field.is_computed_on_read()),
            )?;
        }
        Ok(())
    }

    fn validate_ownership(models: &BTreeMap<String, ModelSchema>) -> Result<(), CrisolError> {
        for schema in models.values() {
            if let Some(owner) = &schema.owner
                && !schema.field(owner).is_ok_and(|field| field.has_column())
            {
                return Err(CrisolError::InvalidDefinition(format!(
                    "{}: the owner `{owner}` must be a stored field",
                    schema.name
                )));
            }
            let Some(company) = &schema.company else {
                continue;
            };
            let stored_link = schema.field(company).is_ok_and(|field| {
                matches!(field.kind, FieldKind::Many2one { .. }) && field.has_column()
            });
            if !stored_link {
                return Err(CrisolError::InvalidDefinition(format!(
                    "{}: the company `{company}` must be a stored many2one",
                    schema.name
                )));
            }
        }
        Ok(())
    }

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
