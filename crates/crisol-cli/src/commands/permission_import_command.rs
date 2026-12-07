use std::path::PathBuf;
use std::sync::Arc;

use crisol_loader::{OdooPermissionImporter, OdooPermissionReader, PermissionImportReport};
use crisol_orm::{Environment, RegistryBuilder};
use sqlx::postgres::PgPoolOptions;

use crate::installed_modules::InstalledModules;
use crate::module_catalog::ModuleCatalog;

/// `crisol permission-import --module odoo_sales ir.model.access.csv rules.xml`:
/// turns Odoo access rows, record rules and `ir.access` records into
/// Crisol permissions, named `<module>.<Odoo id>`.
pub(crate) struct PermissionImportCommand;

impl PermissionImportCommand {
    pub(crate) async fn run(
        database_url: &str,
        catalog: &ModuleCatalog,
        module: &str,
        files: &[PathBuf],
    ) -> Result<(), Box<dyn std::error::Error>> {
        let pool = PgPoolOptions::new()
            .max_connections(1)
            .connect(database_url)
            .await?;
        let installed = InstalledModules::read(&pool).await?;
        let registry = Arc::new(RegistryBuilder::build(&catalog.modules(), &installed)?);
        let mut permissions = Vec::new();
        for path in files {
            let content = std::fs::read_to_string(path)?;
            let name = path.to_string_lossy();
            if OdooPermissionReader::is_odoo_csv(&name) {
                permissions.extend(OdooPermissionReader::read_csv(&name, &content)?);
            } else {
                permissions.extend(OdooPermissionReader::read_xml(
                    &OdooPermissionReader::parse(&content)?,
                ));
            }
        }
        let mut report = PermissionImportReport::default();
        let mut environment = Environment::begin(registry, &pool).await?;
        OdooPermissionImporter::import(&mut environment, module, &permissions, &mut report).await?;
        environment.commit().await?;
        for warning in &report.warnings {
            println!("warning: {warning}");
        }
        println!(
            "permissions: {} created, {} updated, {} skipped",
            report.created, report.updated, report.skipped
        );
        Ok(())
    }
}
