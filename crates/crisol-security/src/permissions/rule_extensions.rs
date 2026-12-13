use std::sync::Arc;

use crisol_orm::sql::SqlFragment;
use crisol_orm::{Environment, Operation, RegistryBuilder};

use crate::{PermissionPolicy, RuleExtension, SecurityError};

pub struct RuleExtensions;

impl RuleExtensions {
    pub fn register(registry: &mut RegistryBuilder, extension: impl RuleExtension + 'static) {
        let extension: Arc<dyn RuleExtension> = Arc::new(extension);
        registry.contribute(extension);
    }

    pub(crate) async fn predicates(
        policy: &PermissionPolicy,
        environment: &mut Environment,
        model: &str,
        operation: &Operation,
        depth: usize,
    ) -> Result<Vec<SqlFragment>, SecurityError> {
        let registry = environment.registry().clone();
        let mut predicates = Vec::new();
        for extension in registry.contributions::<Arc<dyn RuleExtension>>() {
            if extension.model() == model {
                predicates.push(
                    extension
                        .predicate(policy, environment, operation, depth)
                        .await?,
                );
            }
        }
        Ok(predicates)
    }
}
