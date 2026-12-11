use std::panic::Location;

use crisol_orm::Module;
use crisol_orm::sql::SqlIdentifier;
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, PgConnection};

use crate::advisory_lock::AdvisoryLock;
use crate::disposable_database::DisposableDatabase;
use crate::template_scope::TemplateScope;
use crate::test_cluster::TestCluster;
use crate::test_database::TestDatabase;

/// A starting state shared by many tests, built once for the current
/// sources and cloned by each test with `CREATE DATABASE … TEMPLATE`.
///
/// Its advisory lock (named after the template database) is taken
/// exclusively to build it and shared to clone it, so parallel tests and
/// test processes build it once and never clone a half-built template.
/// The key names the state: two callers that build differently must use
/// different keys. Its name carries the fingerprint of the sources it
/// follows (`TemplateScope`): a template built by a test's own code is
/// rebuilt when that test's crate changes, a template of workspace modules
/// only when the build sources change.
pub struct DatabaseTemplate {
    name: String,
}

impl DatabaseTemplate {
    const IS_READY: &'static str = "SELECT datistemplate FROM pg_database WHERE datname = $1";

    /// The template of `key`, built by `build` on an empty database unless
    /// it already exists for the current sources of the caller's crate.
    #[track_caller]
    pub fn prepare<Build>(key: &str, build: Build) -> impl Future<Output = Self>
    where
        Build: AsyncFnOnce(&PgPool),
    {
        Self::prepare_in(TemplateScope::CallerCrate(Location::caller()), key, build)
    }

    /// The template of `key` with `requested` (and what it depends on)
    /// installed among `modules`.
    #[track_caller]
    pub fn with_modules(
        key: &str,
        modules: &[&dyn Module],
        requested: &[&str],
    ) -> impl Future<Output = Self> {
        Self::with_modules_asked_at(Location::caller(), key, modules, requested)
    }

    /// `with_modules`, asked for by the code at `caller`: the template
    /// follows the build sources alone when every module is a workspace
    /// module, else also the caller's crate, which defines the others.
    pub(crate) async fn with_modules_asked_at(
        caller: &'static Location<'static>,
        key: &str,
        modules: &[&dyn Module],
        requested: &[&str],
    ) -> Self {
        let scope = TemplateScope::of_modules(modules, caller, TestCluster::shared().sources());
        Self::prepare_in(scope, key, async |pool: &PgPool| {
            let registry = TestDatabase::registry_of(modules, requested);
            TestDatabase::install(pool, registry, modules).await;
        })
        .await
    }

    /// A new database of one test, a copy of this template.
    pub(crate) async fn instantiate(&self, label: &str) -> DisposableDatabase {
        let mut admin = TestCluster::shared().admin_connection().await;
        AdvisoryLock::acquire_shared(&mut admin, &self.name).await;
        let database = DisposableDatabase::create_on(&mut admin, label, Some(&self.name)).await;
        AdvisoryLock::release_shared(&mut admin, &self.name).await;
        database
    }

    async fn prepare_in<Build>(scope: TemplateScope, key: &str, build: Build) -> Self
    where
        Build: AsyncFnOnce(&PgPool),
    {
        let cluster = TestCluster::shared();
        let name = cluster.template_database_name(key, &scope);
        let mut admin = cluster.admin_connection().await;
        AdvisoryLock::acquire(&mut admin, &name).await;
        if !Self::is_ready(&mut admin, &name).await {
            Self::build(&mut admin, &name, build).await;
        }
        AdvisoryLock::release(&mut admin, &name).await;
        Self { name }
    }

    async fn is_ready(admin: &mut PgConnection, name: &str) -> bool {
        sqlx::query_scalar::<_, bool>(Self::IS_READY)
            .bind(name)
            .fetch_optional(admin)
            .await
            .expect("look up the template database")
            .unwrap_or(false)
    }

    /// Builds the template from scratch (dropping what an interrupted build
    /// left) and marks it as a template nobody connects to.
    async fn build<Build>(admin: &mut PgConnection, name: &str, build: Build)
    where
        Build: AsyncFnOnce(&PgPool),
    {
        let quoted = SqlIdentifier::quote(name).expect("template names are identifiers");
        for statement in [
            format!("DROP DATABASE IF EXISTS {quoted} WITH (FORCE)"),
            format!("CREATE DATABASE {quoted}"),
        ] {
            sqlx::query(AssertSqlSafe(statement))
                .execute(&mut *admin)
                .await
                .expect("create the template database");
        }
        let pool = PgPoolOptions::new()
            .max_connections(DisposableDatabase::POOL_CONNECTIONS)
            .connect(&TestCluster::shared().database_url(name))
            .await
            .expect("connect to the template database");
        build(&pool).await;
        pool.close().await;
        sqlx::query(AssertSqlSafe(format!(
            "ALTER DATABASE {quoted} WITH IS_TEMPLATE true ALLOW_CONNECTIONS false"
        )))
        .execute(admin)
        .await
        .expect("mark the template database");
    }
}
