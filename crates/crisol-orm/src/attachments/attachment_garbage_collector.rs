use std::collections::HashSet;
use std::time::{Duration, SystemTime};

use sqlx::Row;

use super::{Attachment, AttachmentStore};
use crate::sql::{SqlIdentifier, SqlParameters, SqlStatement};
use crate::{Environment, OrmError};

pub struct AttachmentGarbageCollector;

impl AttachmentGarbageCollector {
    pub const DEFAULT_GRACE: Duration = Duration::from_secs(60 * 60);

    pub async fn collect(
        environment: &mut Environment,
        store: &dyn AttachmentStore,
        grace: Duration,
    ) -> Result<usize, OrmError> {
        let referenced = Self::referenced(environment).await?;
        let threshold = SystemTime::now()
            .checked_sub(grace)
            .unwrap_or(SystemTime::UNIX_EPOCH);
        let mut removed = 0;
        for (reference, modified) in store.references().await? {
            if modified < threshold && !referenced.contains(&reference) {
                store.remove(&reference).await?;
                removed += 1;
            }
        }
        Ok(removed)
    }

    async fn referenced(environment: &mut Environment) -> Result<HashSet<String>, OrmError> {
        let checksum_column = SqlIdentifier::quote(Attachment::FIELD_CHECKSUM)?;
        let sql = format!(
            "SELECT DISTINCT {checksum_column} FROM {} WHERE {checksum_column} IS NOT NULL",
            SqlIdentifier::quote(Attachment::TABLE)?
        );
        let rows = environment
            .fetch_all(SqlStatement::new(sql, SqlParameters::new()))
            .await?;
        rows.iter()
            .map(|row| row.try_get::<String, _>(0).map_err(OrmError::from))
            .collect()
    }
}
