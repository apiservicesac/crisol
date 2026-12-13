use std::sync::Arc;

use crisol_core::BoxFuture;
use crisol_orm::sql::{SqlIdentifier, SqlStatement};
use crisol_orm::{ChangeObserver, Environment, OrmError, RegistryBuilder};

use crate::{FieldPermission, Grant, PermissionState};

pub struct PermissionGeneration {
    models: Vec<&'static str>,
}

impl PermissionGeneration {
    pub const OWN_MODELS: [&'static str; 2] = [Grant::NAME, FieldPermission::NAME];

    pub fn register(registry: &mut RegistryBuilder, models: &[&'static str]) {
        let mut watched = Self::OWN_MODELS.to_vec();
        watched.extend_from_slice(models);
        let generation = Arc::new(Self { models: watched });
        registry.change_observer(generation.clone());
        registry.provide(generation);
    }

    pub(crate) fn watches(environment: &Environment, model: &str) -> bool {
        match environment.registry().service::<Arc<Self>>() {
            Some(generation) => generation.models.contains(&model),
            None => Self::OWN_MODELS.contains(&model),
        }
    }

    async fn advance(environment: &mut Environment) -> Result<(), OrmError> {
        let state_table = SqlIdentifier::quote(PermissionState::TABLE)?;
        let generation_column = SqlIdentifier::quote(PermissionState::FIELD_GENERATION)?;
        environment
            .execute(SqlStatement::without_parameters(format!(
                "UPDATE {state_table} SET {generation_column} = {generation_column} + 1"
            )))
            .await?;
        Ok(())
    }
}

impl ChangeObserver for PermissionGeneration {
    fn models(&self) -> &[&'static str] {
        &self.models
    }

    fn changed<'a>(
        &'a self,
        environment: &'a mut Environment,
        _model: &'a str,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::advance(environment))
    }
}
