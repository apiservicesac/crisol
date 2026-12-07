use std::sync::Arc;

use crisol_loader::ViewArchService;
use crisol_orm::{Environment, RegistryBuilder};
use crisol_views::XmlDocumentWriter;
use sqlx::postgres::PgPoolOptions;

use crate::module_catalog::ModuleCatalog;

/// `crisol view base.view_partner_form`: the arch the web client receives.
pub(crate) struct ViewCommand;

impl ViewCommand {
    pub(crate) async fn run(
        database_url: &str,
        catalog: &ModuleCatalog,
        modules: &[String],
        xml_id: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let registry = Arc::new(RegistryBuilder::build(&catalog.modules(), modules)?);
        let pool = PgPoolOptions::new()
            .max_connections(1)
            .connect(database_url)
            .await?;
        let mut environment = Environment::begin(registry, &pool).await?;
        let arch = ViewArchService::resolve(&mut environment, xml_id).await?;
        println!("{}", XmlDocumentWriter::write(&arch));
        Ok(())
    }
}
