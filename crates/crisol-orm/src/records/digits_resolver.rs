use std::collections::HashMap;

use crisol_core::FieldDigits;

use crate::{Environment, ModelSchema, OrmError};

/// The precision and scale of every float and monetary field of a model
/// that declares digits, named precisions read once through the registry's
/// `PrecisionProvider` (Odoo's `get_digits`).
pub(crate) struct DigitsResolver;

impl DigitsResolver {
    pub(crate) async fn resolve(
        environment: &mut Environment,
        schema: &ModelSchema,
    ) -> Result<HashMap<String, (u32, u32)>, OrmError> {
        let names: Vec<String> = schema
            .fields()
            .iter()
            .filter_map(|field| match &field.digits {
                Some(FieldDigits::Named(name)) => Some(name.clone()),
                _ => None,
            })
            .collect();
        let registry = environment.registry().clone();
        let named = match (names.is_empty(), registry.precision_provider()) {
            (false, Some(provider)) => provider.digits(environment, &names).await?,
            _ => HashMap::new(),
        };
        Ok(schema
            .fields()
            .iter()
            .filter_map(|field| {
                let digits = match field.digits.as_ref()? {
                    FieldDigits::Fixed { precision, scale } => (*precision, *scale),
                    FieldDigits::Named(name) => (
                        FieldDigits::NAMED_PRECISION,
                        named
                            .get(name)
                            .copied()
                            .unwrap_or(FieldDigits::DEFAULT_SCALE),
                    ),
                };
                Some((field.name.clone(), digits))
            })
            .collect())
    }
}
