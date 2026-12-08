use std::sync::Arc;

use crisol_core::BoxFuture;

use super::{FieldAccess, FieldAccessLevel};
use crate::{Environment, OrmError};

/// The field access of a model for the environment's user: what the policy
/// grants, narrowed by the fields hidden from everyone and by the access to
/// the `_inherits` parents the model's delegated fields come from.
pub(crate) struct FieldAccessResolver;

impl FieldAccessResolver {
    /// Hidden and read-only fields of `model`, `None` when access is not enforced.
    /// Sensitive fields (password hashes, secrets, tokens) are hidden from
    /// everyone: no read, search, order, grouping or write reaches them
    /// outside `as_superuser`. Fields delegated from an `_inherits` parent
    /// carry the parent's access as well.
    pub(crate) fn resolve<'a>(
        environment: &'a mut Environment,
        model: &'a str,
    ) -> BoxFuture<'a, Result<Option<Arc<FieldAccess>>, OrmError>> {
        Box::pin(async move {
            if !environment.enforces_access() {
                return Ok(None);
            }
            let Some(policy) = environment.access_policy().cloned() else {
                return Ok(None);
            };
            let granted = policy.field_access(environment, model).await?;
            let registry = environment.registry().clone();
            let Ok(schema) = registry.model(model) else {
                return Ok(Some(granted));
            };
            let mut restrictions: Vec<(&str, FieldAccessLevel)> = schema
                .fields()
                .iter()
                .filter(|field| field.confidentiality.is_sensitive())
                .map(|field| (field.name.as_str(), FieldAccessLevel::Hidden))
                .collect();
            let mut parent_accesses = Vec::new();
            for delegation in &schema.delegations {
                if let Some(parent_access) =
                    Self::resolve(environment, &delegation.parent_model).await?
                {
                    parent_accesses.push((delegation.link_field.as_str(), parent_access));
                }
            }
            for (link, parent_access) in &parent_accesses {
                for (field_name, level) in parent_access.restricted() {
                    let delegated = schema.field(field_name).is_ok_and(|field| {
                        field.related.as_ref().is_some_and(|related| {
                            related.delegated_through.as_deref() == Some(*link)
                        })
                    });
                    if delegated {
                        restrictions.push((field_name, level));
                    }
                }
            }
            if restrictions.is_empty() {
                return Ok(Some(granted));
            }
            Ok(Some(Arc::new(granted.restricting(restrictions))))
        })
    }
}
