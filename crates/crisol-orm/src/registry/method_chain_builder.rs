use std::collections::{BTreeMap, HashMap};

use crisol_core::CrisolError;

use super::{MethodOverride, MethodRegistration, ModelSchema};
use crate::access::Operation;
use crate::{MethodChain, MethodDefinition, MethodLink};

/// Chains each model's methods: the declaration first, then the overrides
/// of the modules depending on it in load order; models get the methods of
/// the abstract models they inherit, with the overrides made on those.
pub(crate) struct MethodChainBuilder<'registry> {
    models: &'registry BTreeMap<String, ModelSchema>,
    abstract_models: &'registry BTreeMap<String, ModelSchema>,
}

impl<'registry> MethodChainBuilder<'registry> {
    pub(crate) fn build(
        models: &'registry BTreeMap<String, ModelSchema>,
        abstract_models: &'registry BTreeMap<String, ModelSchema>,
        registrations: Vec<MethodRegistration>,
        overrides: Vec<MethodOverride>,
    ) -> Result<HashMap<(String, String), MethodChain>, CrisolError> {
        Self {
            models,
            abstract_models,
        }
        .chains(registrations, overrides)
    }

    fn chains(
        &self,
        registrations: Vec<MethodRegistration>,
        overrides: Vec<MethodOverride>,
    ) -> Result<HashMap<(String, String), MethodChain>, CrisolError> {
        let mut chains: HashMap<(String, String), (MethodDefinition, Vec<MethodLink>)> =
            HashMap::new();
        for MethodRegistration {
            module,
            model,
            method,
            definition,
        } in registrations
        {
            if !self.models.contains_key(&model) && !self.abstract_models.contains_key(&model) {
                return Err(CrisolError::UnknownModel(model));
            }
            if let Some(permission) = &definition.permission
                && Operation::from_permission(&model, permission).is_none()
            {
                return Err(CrisolError::InvalidDefinition(format!(
                    "method `{model}.{method}`: the permission `{permission}` must be `{model}.<operation>`"
                )));
            }
            let link = MethodLink {
                module,
                handler: definition.handler.clone(),
            };
            if chains
                .insert((model.clone(), method.clone()), (definition, vec![link]))
                .is_some()
            {
                return Err(CrisolError::InvalidDefinition(format!(
                    "method `{model}.{method}` is declared twice"
                )));
            }
        }
        let (mixin_overrides, model_overrides): (Vec<_>, Vec<_>) = overrides
            .into_iter()
            .partition(|method_override| self.abstract_models.contains_key(&method_override.model));
        for method_override in mixin_overrides {
            Self::push_override(&mut chains, method_override)?;
        }
        self.inherit_methods(&mut chains);
        for method_override in model_overrides {
            Self::push_override(&mut chains, method_override)?;
        }
        Ok(chains
            .into_iter()
            .filter(|((model, _), _)| self.models.contains_key(model))
            .map(|((model, method), (definition, links))| {
                let chain = MethodChain::new(
                    &model,
                    &method,
                    definition.exposure,
                    &definition.description,
                    links,
                )
                .with_permission(Self::own_permission(&model, definition.permission));
                ((model, method), chain)
            })
            .collect())
    }

    /// Gives every model the methods of the abstract models it inherits,
    /// unless it declares a method of the same name itself.
    fn inherit_methods(
        &self,
        chains: &mut HashMap<(String, String), (MethodDefinition, Vec<MethodLink>)>,
    ) {
        for schema in self.models.values() {
            for mixin in &schema.inherit {
                let inherited: Vec<(String, (MethodDefinition, Vec<MethodLink>))> = chains
                    .iter()
                    .filter(|((model, _), _)| model == mixin)
                    .map(|((_, method), chain)| (method.clone(), chain.clone()))
                    .collect();
                for (method, chain) in inherited {
                    chains.entry((schema.name.clone(), method)).or_insert(chain);
                }
            }
        }
    }

    fn push_override(
        chains: &mut HashMap<(String, String), (MethodDefinition, Vec<MethodLink>)>,
        method_override: MethodOverride,
    ) -> Result<(), CrisolError> {
        let MethodOverride {
            module,
            model,
            method,
            handler,
        } = method_override;
        let (_, links) = chains
            .get_mut(&(model.clone(), method.clone()))
            .ok_or(CrisolError::UnknownMethod { model, method })?;
        links.push(MethodLink { module, handler });
        Ok(())
    }

    /// A named permission declared on an abstract model (`mail.thread.post`)
    /// becomes the same operation of each model inheriting it.
    fn own_permission(model: &str, permission: Option<String>) -> Option<String> {
        let permission = permission?;
        let operation = permission.rsplit('.').next().unwrap_or_default();
        Some(format!("{model}.{operation}"))
    }
}
