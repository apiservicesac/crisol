use std::sync::Arc;
use std::time::Duration;

use crisol_jobs::{JobRuntime, JobWorkerPool, Shutdown, WorkerSettings};
use crisol_loader::{CatalogLanguageLoader, TranslationCatalog};
use crisol_orm::{
    DiskAttachmentStore, EnvironmentServices, PdfEngine, RegistryBuilder, RegistryHandle,
};
use crisol_pdf::{PaperMuncherBinary, PaperMuncherPdfEngine};
use crisol_security::{AttemptLimiter, PermissionEngine};
use crisol_server::{CrisolServer, FieldLabelCache, RequestStatistics, ServerState};
use crisol_transport::EgressPolicy;
use sqlx::postgres::PgPoolOptions;

use crate::installed_modules::InstalledModules;
use crate::module_catalog::ModuleCatalog;
use crate::pdf_engine_choice::PdfEngineChoice;
use crate::serve_options::ServeOptions;
use crate::termination_signal::TerminationSignal;

/// `crisol serve`: the API and the web client (`--role web`), the job
/// workers and the scheduler (`--role worker`), or both (`--role all`), for
/// the modules installed in the database. Ctrl+C or `SIGTERM` stops it
/// after the requests and jobs in flight.
pub(crate) struct ServeCommand;

impl ServeCommand {
    pub(crate) const DEFAULT_POOL_SIZE: u32 = 16;
    pub(crate) const DEFAULT_ACQUIRE_TIMEOUT: Duration = Duration::from_secs(30);

    pub(crate) async fn run(
        database_url: &str,
        catalog: &ModuleCatalog,
        options: ServeOptions,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if options.allow_private_egress {
            EgressPolicy::allow_private_networks();
        }
        let pool = PgPoolOptions::new()
            .max_connections(options.db_pool_size)
            .acquire_timeout(options.db_acquire_timeout)
            .connect(database_url)
            .await?;
        let installed = InstalledModules::read(&pool).await?;
        let modules = catalog.modules();
        let registry = RegistryHandle::new(Arc::new(RegistryBuilder::build(&modules, &installed)?));
        println!("modules: {}", registry.current().module_order().join(", "));
        println!("filestore: {}", options.filestore.display());
        let permissions = PermissionEngine::new();
        let attachment_store = Arc::new(DiskAttachmentStore::new(&options.filestore));
        let translations = Arc::new(TranslationCatalog::from_modules(&modules)?);
        let pdf_engine = Self::pdf_engine(&options).await;
        let (stop, shutdown) = Shutdown::channel();
        tokio::spawn(async move {
            TerminationSignal::received().await;
            let _ = stop.send(true);
        });
        let workers = options.role.runs_jobs().then(|| {
            let runtime = JobRuntime {
                pool: pool.clone(),
                registry: registry.clone(),
                permissions: permissions.clone(),
                services: EnvironmentServices {
                    attachment_store: Some(attachment_store.clone()),
                    pdf_engine: pdf_engine.clone(),
                    translator: Some(translations.clone()),
                    language_loader: Some(Arc::new(CatalogLanguageLoader::new(
                        translations.clone(),
                    ))),
                },
            };
            let mut settings = WorkerSettings::new(&Self::worker_name());
            settings.concurrency = options.job_workers;
            settings.job_timeout = options.job_timeout;
            tokio::spawn(JobWorkerPool::new(runtime, settings).run(shutdown.clone()))
        });
        if options.role.serves_web() {
            let state = ServerState {
                registry,
                modules: Arc::new(catalog.shared_modules()),
                pool,
                translations,
                permissions,
                secure_cookie: options.secure_cookie,
                attachment_store,
                pdf_engine,
                max_upload_bytes: options.max_upload_bytes,
                attempts: Arc::new(AttemptLimiter::new()),
                trusted_proxies: Arc::new(options.trusted_proxies),
                statistics: Arc::new(RequestStatistics::default()),
                field_labels: Arc::new(FieldLabelCache::default()),
            };
            let router = CrisolServer::router(state, options.web_directory.as_deref());
            let mut stopping = shutdown;
            CrisolServer::serve(router, options.listen, async move {
                stopping.requested().await;
            })
            .await?;
        }
        if let Some(workers) = workers {
            workers.await?;
        }
        Ok(())
    }

    /// The engine of `--pdf-engine`; without its program the server still
    /// runs, printing reports as HTML only.
    async fn pdf_engine(options: &ServeOptions) -> Option<Arc<dyn PdfEngine>> {
        if options.pdf_engine == PdfEngineChoice::None {
            println!("pdf engine: none, reports print as HTML only");
            return None;
        }
        let located = PaperMuncherBinary::locate(options.paper_muncher_path.as_deref());
        let binary = match located {
            Ok(binary) => binary,
            Err(error) => {
                println!("pdf engine: {error}; reports print as HTML only");
                return None;
            }
        };
        match PaperMuncherBinary::version(&binary).await {
            Ok(version) => {
                println!(
                    "pdf engine: paper-muncher {version} at {}",
                    binary.display()
                );
                Some(Arc::new(PaperMuncherPdfEngine::new(binary)) as Arc<dyn PdfEngine>)
            }
            Err(error) => {
                println!("pdf engine: {error}; reports print as HTML only");
                None
            }
        }
    }

    /// `host:pid`, naming this process in the jobs it runs.
    fn worker_name() -> String {
        let host = std::env::var("HOSTNAME").unwrap_or_else(|_| "crisol".to_owned());
        format!("{host}:{}", std::process::id())
    }
}
