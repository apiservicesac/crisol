use std::sync::Arc;

use crisol_loader::{LanguageInstaller, TranslationCatalog, TranslationOverwrite};
use crisol_orm::{Environment, RegistryBuilder};
use sqlx::postgres::PgPoolOptions;

use crate::installed_modules::InstalledModules;
use crate::module_catalog::ModuleCatalog;

/// `crisol language-install es_PE`: activates languages and loads the terms
/// of every installed module for them.
pub(crate) struct LanguageInstallCommand;

impl LanguageInstallCommand {
    pub(crate) async fn run(
        database_url: &str,
        catalog: &ModuleCatalog,
        codes: &[String],
        overwrite: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let pool = PgPoolOptions::new()
            .max_connections(1)
            .connect(database_url)
            .await?;
        let installed = InstalledModules::read(&pool).await?;
        let modules = catalog.modules();
        let registry = Arc::new(RegistryBuilder::build(&modules, &installed)?);
        let translations = TranslationCatalog::from_modules(&modules)?;
        let overwrite = if overwrite {
            TranslationOverwrite::Everything
        } else {
            TranslationOverwrite::UpdatableRecords
        };
        let mut environment = Environment::begin(registry, &pool).await?;
        LanguageInstaller::install(&mut environment, &translations, codes, overwrite).await?;
        environment.commit().await?;
        println!("languages installed: {}", codes.join(", "));
        Ok(())
    }
}
