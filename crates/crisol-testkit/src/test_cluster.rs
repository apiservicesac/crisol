use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

use crisol_orm::sql::SqlIdentifier;
use sqlx::{Connection, PgConnection};

use crate::blocking_runtime::BlockingRuntime;
use crate::run_lease::RunLease;
use crate::source_fingerprint::SourceFingerprint;
use crate::stale_database_sweeper::StaleDatabaseSweeper;
use crate::template_scope::TemplateScope;

/// The dev PostgreSQL the tests run on (`DATABASE_URL`) and how this
/// process names its databases there. Every name starts with the checkout's
/// prefix (`CRISOL_TEST_DATABASE_PREFIX`), so checkouts never touch each
/// other's databases:
///
/// - `<prefix>_r<run token>_<number>_<label>`: one per test, dropped when the
///   test ends; swept by a later run if the process died first.
/// - `<prefix>_t<source fingerprint>_<key>`: a template, kept between runs
///   while the content of the sources it follows does not change (see
///   `SourceFingerprint`).
pub(crate) struct TestCluster {
    admin_url: String,
    server_url: String,
    prefix: String,
    sources: SourceFingerprint,
    run: RunLease,
}

impl TestCluster {
    const DEFAULT_PREFIX: &'static str = "crisol_test";
    const RUN_MARKER: &'static str = "_r";
    const TEMPLATE_MARKER: &'static str = "_t";

    /// The cluster of this process, started (and swept) on first use.
    pub(crate) fn shared() -> &'static Self {
        static SHARED: OnceLock<TestCluster> = OnceLock::new();
        SHARED.get_or_init(Self::start)
    }

    fn start() -> Self {
        let admin_url =
            std::env::var("DATABASE_URL").expect("DATABASE_URL must point to the dev database");
        let prefix = std::env::var("CRISOL_TEST_DATABASE_PREFIX")
            .unwrap_or_else(|_| Self::DEFAULT_PREFIX.to_owned());
        let (server_url, _) = admin_url
            .rsplit_once('/')
            .expect("DATABASE_URL names a database");
        let cluster = Self {
            server_url: server_url.to_owned(),
            sources: SourceFingerprint::of_workspace(),
            run: RunLease::acquire(&admin_url),
            admin_url,
            prefix,
        };
        let sweeper = StaleDatabaseSweeper::new(
            cluster.admin_url.clone(),
            cluster.run_prefix(),
            cluster.template_prefix(),
            cluster.sources.current().map(str::to_owned).collect(),
        );
        BlockingRuntime::run(sweeper.sweep()).expect("stale test databases are swept");
        cluster
    }

    /// A connection to the maintenance database, to create and drop others.
    pub(crate) async fn admin_connection(&self) -> PgConnection {
        PgConnection::connect(&self.admin_url)
            .await
            .expect("connect to the dev database")
    }

    pub(crate) fn admin_url(&self) -> &str {
        &self.admin_url
    }

    pub(crate) fn database_url(&self, name: &str) -> String {
        format!("{}/{name}", self.server_url)
    }

    /// A new name for a test database of this run, unique in the process.
    pub(crate) fn run_database_name(&self, label: &str) -> String {
        static NEXT_NUMBER: AtomicU64 = AtomicU64::new(1);
        let number = NEXT_NUMBER.fetch_add(1, Ordering::Relaxed);
        let mut name = format!("{}{}_{number}_{label}", self.run_prefix(), self.run.token());
        name.truncate(SqlIdentifier::MAX_LENGTH);
        name.trim_end_matches('_').to_owned()
    }

    pub(crate) fn sources(&self) -> &SourceFingerprint {
        &self.sources
    }

    /// The template database of `key` for the current sources of `scope`.
    pub(crate) fn template_database_name(&self, key: &str, scope: &TemplateScope) -> String {
        let fingerprint = scope.fingerprint(&self.sources);
        let name = format!("{}{fingerprint}_{key}", self.template_prefix());
        assert!(
            name.len() <= SqlIdentifier::MAX_LENGTH,
            "template key `{key}` is too long for a database name"
        );
        name
    }

    fn run_prefix(&self) -> String {
        format!("{}{}", self.prefix, Self::RUN_MARKER)
    }

    fn template_prefix(&self) -> String {
        format!("{}{}", self.prefix, Self::TEMPLATE_MARKER)
    }
}
