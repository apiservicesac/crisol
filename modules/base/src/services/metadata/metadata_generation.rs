use crisol_core::BoxFuture;
use crisol_loader::{Language, ReflectedField, ReflectedModel, ReflectedSelection, View};
use crisol_orm::sql::{SqlIdentifier, SqlStatement};
use crisol_orm::{ChangeObserver, Environment, OrmError};

use crate::models::{Filter, Menu, MetadataState, UrlAction, WindowAction};

/// Advances the metadata generation whenever what the web client keeps between visits changes.
pub struct MetadataGeneration;

impl MetadataGeneration {
    pub const WATCHED_MODELS: [&'static str; 9] = [
        View::NAME,
        ReflectedModel::NAME,
        ReflectedField::NAME,
        ReflectedSelection::NAME,
        Language::NAME,
        Menu::NAME,
        WindowAction::NAME,
        UrlAction::NAME,
        Filter::NAME,
    ];

    async fn advance(environment: &mut Environment) -> Result<(), OrmError> {
        let state_table = SqlIdentifier::quote(MetadataState::TABLE)?;
        let generation_column = SqlIdentifier::quote(MetadataState::FIELD_GENERATION)?;
        environment
            .execute(SqlStatement::without_parameters(format!(
                "UPDATE {state_table} SET {generation_column} = {generation_column} + 1"
            )))
            .await?;
        Ok(())
    }
}

impl ChangeObserver for MetadataGeneration {
    fn models(&self) -> &[&'static str] {
        &Self::WATCHED_MODELS
    }

    fn changed<'a>(
        &'a self,
        environment: &'a mut Environment,
        _model: &'a str,
    ) -> BoxFuture<'a, Result<(), OrmError>> {
        Box::pin(Self::advance(environment))
    }
}
