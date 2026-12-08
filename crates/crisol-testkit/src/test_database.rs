use std::panic::Location;
use std::sync::Arc;

use crisol_loader::ModuleInstaller;
use crisol_orm::{Environment, Module, Registry, RegistryBuilder, SchemaSynchronizer};
use sqlx::postgres::PgPool;

use crate::database_template::DatabaseTemplate;
use crate::disposable_database::DisposableDatabase;

/// A test's own database with the registry of the modules it works with.
pub struct TestDatabase {
    pub pool: PgPool,
    pub registry: Arc<Registry>,
    database: DisposableDatabase,
}

impl TestDatabase {
    /// The company of a fresh database (`base.main_company`).
    pub const MAIN_COMPANY: i64 = 1;

    /// A copy of the template where `modules` are installed, the last one
    /// being the module under test (the template is named after it): list
    /// it after what it depends on, `&[&BaseModule, &MailModule]`.
    #[track_caller]
    pub fn with_modules(label: &str, modules: &[&dyn Module]) -> impl Future<Output = Self> {
        let caller = Location::caller();
        async move {
            let names: Vec<String> = modules
                .iter()
                .map(|module| module.manifest().name)
                .collect();
            let requested: Vec<&str> = names.iter().map(String::as_str).collect();
            let key = requested.last().copied().expect("at least one module");
            Self::installed_from_template_asked_at(caller, key, label, modules, &requested).await
        }
    }

    /// An empty database with the tables of the registry's models.
    pub async fn synchronized(label: &str, modules: &[&dyn Module], requested: &[&str]) -> Self {
        let database = Self::new(DisposableDatabase::create(label).await, modules, requested);
        let mut environment = database.environment().await;
        SchemaSynchronizer::synchronize(&mut environment)
            .await
            .expect("schema synchronizes");
        environment.commit().await.expect("schema commits");
        database
    }

    /// An empty database where `requested` (and what it depends on) is
    /// installed among `modules`.
    pub async fn installed(label: &str, modules: &[&dyn Module], requested: &[&str]) -> Self {
        let database = Self::new(DisposableDatabase::create(label).await, modules, requested);
        Self::install(&database.pool, database.registry.clone(), modules).await;
        database
    }

    /// A copy of `template`, used with the registry of `requested` among
    /// `modules`.
    pub async fn from_template(
        template: &DatabaseTemplate,
        label: &str,
        modules: &[&dyn Module],
        requested: &[&str],
    ) -> Self {
        Self::new(template.instantiate(label).await, modules, requested)
    }

    /// A copy of the template of `key`, where `requested` (and what it
    /// depends on) is installed among `modules`.
    #[track_caller]
    pub fn installed_from_template(
        key: &str,
        label: &str,
        modules: &[&dyn Module],
        requested: &[&str],
    ) -> impl Future<Output = Self> {
        Self::installed_from_template_asked_at(Location::caller(), key, label, modules, requested)
    }

    async fn installed_from_template_asked_at(
        caller: &'static Location<'static>,
        key: &str,
        label: &str,
        modules: &[&dyn Module],
        requested: &[&str],
    ) -> Self {
        let template =
            DatabaseTemplate::with_modules_asked_at(caller, key, modules, requested).await;
        Self::from_template(&template, label, modules, requested).await
    }

    pub async fn environment(&self) -> Environment {
        Environment::begin(self.registry.clone(), &self.pool)
            .await
            .expect("an environment begins")
    }

    /// An environment working in the main company, as most tests do.
    pub async fn company_environment(&self) -> Environment {
        self.environment().await.with_context(|context| {
            context
                .with_companies(vec![Self::MAIN_COMPANY])
                .with_company(Self::MAIN_COMPANY)
        })
    }

    /// The name of the database, unique in the run.
    pub fn name(&self) -> &str {
        self.database.name()
    }

    pub fn registry_of(modules: &[&dyn Module], requested: &[&str]) -> Arc<Registry> {
        let requested: Vec<String> = requested.iter().map(|name| (*name).to_owned()).collect();
        Arc::new(RegistryBuilder::build(modules, &requested).expect("registry builds"))
    }

    /// Installs the registry's modules in one committed transaction.
    pub(crate) async fn install(pool: &PgPool, registry: Arc<Registry>, modules: &[&dyn Module]) {
        let mut environment = Environment::begin(registry, pool)
            .await
            .expect("an environment begins");
        ModuleInstaller::install(&mut environment, modules)
            .await
            .expect("modules install");
        environment.commit().await.expect("installation commits");
    }

    fn new(database: DisposableDatabase, modules: &[&dyn Module], requested: &[&str]) -> Self {
        Self {
            pool: database.pool.clone(),
            registry: Self::registry_of(modules, requested),
            database,
        }
    }
}
