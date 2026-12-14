use crisol_core::{BoxFuture, ContentHash, CrisolError};
use crisol_orm::sql::SqlStatement;
use crisol_orm::{Environment, OrmError};
use crisol_security::{PermissionState, SessionInfoProvider, UserContext};
use serde_json::{Map, Value as Json};
use sqlx::Row;

use crate::models::MetadataState;

/// The version of the views, fields, menus and favorites a user sees, under which the web client keeps them.
pub struct MetadataVersion;

impl MetadataVersion {
    pub const KEY: &'static str = "metadata_version";

    async fn describe(
        environment: &mut Environment,
        user: &UserContext,
    ) -> Result<Map<String, Json>, OrmError> {
        let sql = format!(
            "SELECT {}, {}",
            MetadataState::current_generation()?,
            PermissionState::current_generation()?
        );
        let rows = environment
            .fetch_all(SqlStatement::without_parameters(sql))
            .await?;
        let row = rows
            .first()
            .ok_or_else(|| CrisolError::Internal("no metadata generation".to_owned()))?;
        let (metadata, permissions): (i64, i64) = (row.try_get(0)?, row.try_get(1)?);
        let source = format!(
            "{metadata}|{permissions}|{}|{}|{}|{:?}|{}|{}",
            user.user_id,
            user.language,
            user.company_id,
            user.group_ids,
            environment.registry().module_order().join(","),
            env!("CARGO_PKG_VERSION"),
        );
        let mut details = Map::new();
        details.insert(
            Self::KEY.to_owned(),
            Json::String(ContentHash::of(source.as_bytes())),
        );
        Ok(details)
    }
}

impl SessionInfoProvider for MetadataVersion {
    fn describe<'a>(
        &'a self,
        environment: &'a mut Environment,
        user: &'a UserContext,
    ) -> BoxFuture<'a, Result<Map<String, Json>, OrmError>> {
        Box::pin(Self::describe(environment, user))
    }
}
