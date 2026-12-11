use crisol_orm::sql::SqlIdentifier;
use sqlx::{AssertSqlSafe, Connection, PgConnection};

use crate::advisory_lock::AdvisoryLock;
use crate::run_lease::RunLease;
use crate::source_fingerprint::SourceFingerprint;

pub(crate) struct StaleDatabaseSweeper {
    admin_url: String,
    run_prefix: String,
    template_prefix: String,
    fingerprints: Vec<String>,
}

impl StaleDatabaseSweeper {
    const PREFIXED_DATABASES: &'static str =
        "SELECT datname FROM pg_database WHERE starts_with(datname, $1) ORDER BY datname";

    pub(crate) fn new(
        admin_url: String,
        run_prefix: String,
        template_prefix: String,
        fingerprints: Vec<String>,
    ) -> Self {
        Self {
            admin_url,
            run_prefix,
            template_prefix,
            fingerprints,
        }
    }

    pub(crate) async fn sweep(self) {
        let mut connection = PgConnection::connect(&self.admin_url)
            .await
            .expect("connect to the dev database");
        for name in Self::databases(&mut connection, &self.run_prefix).await {
            let Some(token) = Self::code_after(&name, &self.run_prefix, RunLease::TOKEN_LENGTH)
            else {
                continue;
            };
            let lock_name = RunLease::lock_name(token);
            if AdvisoryLock::try_acquire(&mut connection, &lock_name).await {
                Self::drop_database(&mut connection, &name).await;
                AdvisoryLock::release(&mut connection, &lock_name).await;
            }
        }
        for name in Self::databases(&mut connection, &self.template_prefix).await {
            let fingerprint =
                Self::code_after(&name, &self.template_prefix, SourceFingerprint::LENGTH);
            if fingerprint.is_none_or(|fingerprint| {
                self.fingerprints
                    .iter()
                    .any(|current| current == fingerprint)
            }) {
                continue;
            }
            if AdvisoryLock::try_acquire(&mut connection, &name).await {
                Self::drop_database(&mut connection, &name).await;
                AdvisoryLock::release(&mut connection, &name).await;
            }
        }
    }

    async fn databases(connection: &mut PgConnection, prefix: &str) -> Vec<String> {
        sqlx::query_scalar(Self::PREFIXED_DATABASES)
            .bind(prefix)
            .fetch_all(connection)
            .await
            .expect("list the test databases")
    }

    fn code_after<'name>(name: &'name str, prefix: &str, length: usize) -> Option<&'name str> {
        let rest = name.strip_prefix(prefix)?;
        let code = rest.get(..length)?;
        let well_formed = code.chars().all(|character| character.is_ascii_hexdigit())
            && rest[length..].starts_with('_');
        well_formed.then_some(code)
    }

    async fn drop_database(connection: &mut PgConnection, name: &str) {
        let quoted = SqlIdentifier::quote(name).expect("test database names are identifiers");
        sqlx::query(AssertSqlSafe(format!(
            "ALTER DATABASE {quoted} WITH IS_TEMPLATE false"
        )))
        .execute(&mut *connection)
        .await
        .ok();
        sqlx::query(AssertSqlSafe(format!(
            "DROP DATABASE IF EXISTS {quoted} WITH (FORCE)"
        )))
        .execute(connection)
        .await
        .expect("drop a stale test database");
    }
}
