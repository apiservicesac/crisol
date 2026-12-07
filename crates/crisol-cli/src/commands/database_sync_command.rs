use std::sync::Arc;

use crisol_orm::{Environment, RegistryBuilder, SchemaSynchronizer};
use sqlx::postgres::PgPoolOptions;

use crate::module_catalog::ModuleCatalog;

/// `crisol db-sync`: aligns the database schema with the installed modules.
pub(crate) struct DatabaseSyncCommand;

impl DatabaseSyncCommand {
    pub(crate) async fn run(
        database_url: &str,
        catalog: &ModuleCatalog,
        modules: &[String],
    ) -> Result<(), Box<dyn std::error::Error>> {
        let registry = Arc::new(RegistryBuilder::build(&catalog.modules(), modules)?);
        let pool = PgPoolOptions::new()
            .max_connections(2)
            .connect(database_url)
            .await?;
        let mut environment = Environment::begin(registry, &pool).await?;
        let report = SchemaSynchronizer::synchronize(&mut environment).await?;
        environment.commit().await?;
        println!("tables created: {}", report.tables_created.join(", "));
        println!("columns added: {}", report.columns_added.len());
        println!(
            "foreign keys added: {}, indexes ensured: {}",
            report.foreign_keys_added, report.indexes_ensured
        );
        Ok(())
    }
}
