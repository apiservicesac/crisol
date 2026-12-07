use std::sync::Arc;

use crisol_loader::ModuleInstaller;
use crisol_orm::{Environment, RegistryBuilder};
use sqlx::postgres::PgPoolOptions;

use crate::installed_modules::InstalledModules;
use crate::module_catalog::ModuleCatalog;

/// `crisol module-install sale,stock`: one transaction, all or nothing. The
/// modules already installed are updated with them, as Odoo keeps every
/// installed module in its registry; their records no longer shipped are
/// removed.
pub(crate) struct ModuleInstallCommand;

impl ModuleInstallCommand {
    pub(crate) async fn run(
        database_url: &str,
        catalog: &ModuleCatalog,
        modules: &[String],
    ) -> Result<(), Box<dyn std::error::Error>> {
        let available = catalog.modules();
        let pool = PgPoolOptions::new()
            .max_connections(2)
            .connect(database_url)
            .await?;
        let mut requested = InstalledModules::read(&pool).await.unwrap_or_default();
        requested.extend(modules.iter().cloned());
        requested.sort();
        requested.dedup();
        let registry = Arc::new(RegistryBuilder::build(&available, &requested)?);
        let mut environment = Environment::begin(registry, &pool).await?;
        let report = ModuleInstaller::install(&mut environment, &available).await?;
        environment.commit().await?;
        println!("modules: {}", report.modules.join(", "));
        println!(
            "tables created: {}, columns added: {}",
            report.schema.tables_created.len(),
            report.schema.columns_added.len()
        );
        println!("identifiers renamed: {}", report.identifiers_renamed);
        println!(
            "records created: {}, updated: {}, removed: {}",
            report.records_created,
            report.records_updated,
            report.orphans_removed.len()
        );
        for (xml_id, reason) in &report.orphans_kept {
            println!("kept {xml_id}, no longer shipped: {reason}");
        }
        Ok(())
    }
}
