use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use crisol_orm::{AttachmentGarbageCollector, DiskAttachmentStore, Environment, RegistryBuilder};
use sqlx::postgres::PgPoolOptions;

use crate::installed_modules::InstalledModules;
use crate::module_catalog::ModuleCatalog;

/// `crisol attachment-gc`: deletes the stored contents no attachment uses.
pub(crate) struct AttachmentGcCommand;

impl AttachmentGcCommand {
    pub(crate) async fn run(
        database_url: &str,
        catalog: &ModuleCatalog,
        filestore: &Path,
        grace_minutes: u64,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let pool = PgPoolOptions::new()
            .max_connections(1)
            .connect(database_url)
            .await?;
        let installed = InstalledModules::read(&pool).await?;
        let registry = Arc::new(RegistryBuilder::build(&catalog.modules(), &installed)?);
        let store = DiskAttachmentStore::new(filestore);
        let mut environment = Environment::begin(registry, &pool).await?;
        let removed = AttachmentGarbageCollector::collect(
            &mut environment,
            &store,
            Duration::from_secs(grace_minutes * 60),
        )
        .await?;
        environment.rollback().await?;
        println!(
            "{removed} unreferenced contents deleted from {}",
            filestore.display()
        );
        Ok(())
    }
}
