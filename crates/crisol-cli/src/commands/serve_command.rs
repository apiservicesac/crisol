use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use crisol_loader::TranslationCatalog;
use crisol_orm::{DiskAttachmentStore, RegistryBuilder, RegistryHandle};
use crisol_security::PermissionEngine;
use crisol_server::{CrisolServer, ServerState};
use sqlx::postgres::PgPoolOptions;

use crate::installed_modules::InstalledModules;
use crate::module_catalog::ModuleCatalog;

/// `crisol serve`: the API and the web client for the modules installed in the database.
pub struct ServeCommand;

impl ServeCommand {
    pub const POOL_SIZE: u32 = 16;

    pub async fn run(
        database_url: &str,
        catalog: &ModuleCatalog,
        listen: SocketAddr,
        web_directory: Option<&Path>,
        secure_cookie: bool,
        filestore: &Path,
        max_upload_bytes: usize,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let pool = PgPoolOptions::new()
            .max_connections(Self::POOL_SIZE)
            .connect(database_url)
            .await?;
        let installed = InstalledModules::read(&pool).await?;
        let modules = catalog.modules();
        let registry = Arc::new(RegistryBuilder::build(&modules, &installed)?);
        let translations = Arc::new(TranslationCatalog::from_modules(&modules)?);
        println!("modules: {}", registry.module_order().join(", "));
        println!("filestore: {}", filestore.display());
        let state = ServerState {
            registry: RegistryHandle::new(registry),
            modules: Arc::new(catalog.shared_modules()),
            pool,
            translations,
            permissions: PermissionEngine::new(),
            secure_cookie,
            attachment_store: Arc::new(DiskAttachmentStore::new(filestore)),
            max_upload_bytes,
        };
        let router = CrisolServer::router(state, web_directory);
        CrisolServer::serve(router, listen).await?;
        Ok(())
    }
}
