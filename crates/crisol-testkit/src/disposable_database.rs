use crisol_orm::sql::SqlIdentifier;
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, PgConnection};

use crate::blocking_runtime::BlockingRuntime;
use crate::test_cluster::TestCluster;

/// A database of its own for one test, dropped when the value is dropped:
/// at the end of the test, or while unwinding from a failed assertion.
pub struct DisposableDatabase {
    name: String,
    pub pool: PgPool,
}

impl DisposableDatabase {
    /// Connections of the pool a test works with.
    pub(crate) const POOL_CONNECTIONS: u32 = 4;

    /// An empty database.
    pub async fn create(label: &str) -> Self {
        let cluster = TestCluster::shared();
        let mut admin = cluster.admin_connection().await;
        Self::create_on(&mut admin, label, None).await
    }

    /// A new database on `admin`'s server, a copy of `template` if given.
    pub(crate) async fn create_on(
        admin: &mut PgConnection,
        label: &str,
        template: Option<&str>,
    ) -> Self {
        let cluster = TestCluster::shared();
        let name = cluster.run_database_name(label);
        let quoted = SqlIdentifier::quote(&name).expect("test labels are identifiers");
        let statement = match template {
            Some(template) => format!(
                "CREATE DATABASE {quoted} TEMPLATE {}",
                SqlIdentifier::quote(template).expect("template names are identifiers")
            ),
            None => format!("CREATE DATABASE {quoted}"),
        };
        sqlx::query(AssertSqlSafe(statement))
            .execute(admin)
            .await
            .expect("create the test database");
        let pool = PgPoolOptions::new()
            .max_connections(Self::POOL_CONNECTIONS)
            .connect(&cluster.database_url(&name))
            .await
            .expect("connect to the test database");
        Self { name, pool }
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

impl Drop for DisposableDatabase {
    fn drop(&mut self) {
        let admin_url = TestCluster::shared().admin_url().to_owned();
        let Ok(quoted) = SqlIdentifier::quote(&self.name) else {
            return;
        };
        let dropped = BlockingRuntime::run(async move {
            let mut admin = <PgConnection as sqlx::Connection>::connect(&admin_url).await?;
            sqlx::query(AssertSqlSafe(format!(
                "DROP DATABASE IF EXISTS {quoted} WITH (FORCE)"
            )))
            .execute(&mut admin)
            .await
            .map(|_| ())
        });
        if !matches!(dropped, Ok(Ok(()))) {
            eprintln!(
                "test database {} was left for the next run to sweep",
                self.name
            );
        }
    }
}
