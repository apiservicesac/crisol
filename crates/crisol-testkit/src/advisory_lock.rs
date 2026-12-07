use sqlx::PgConnection;

/// PostgreSQL session advisory locks named by text, shared by every test
/// process of every checkout on the dev server. The name is hashed by the
/// server, so all processes agree on the key.
pub(crate) struct AdvisoryLock;

impl AdvisoryLock {
    const ACQUIRE: &'static str = "SELECT pg_advisory_lock(hashtextextended($1, 0))";
    const ACQUIRE_SHARED: &'static str = "SELECT pg_advisory_lock_shared(hashtextextended($1, 0))";
    const TRY_ACQUIRE: &'static str = "SELECT pg_try_advisory_lock(hashtextextended($1, 0))";
    const RELEASE: &'static str = "SELECT pg_advisory_unlock(hashtextextended($1, 0))";
    const RELEASE_SHARED: &'static str =
        "SELECT pg_advisory_unlock_shared(hashtextextended($1, 0))";

    /// Waits until no other session holds the lock in any mode.
    pub(crate) async fn acquire(connection: &mut PgConnection, name: &str) {
        Self::wait(connection, Self::ACQUIRE, name).await;
    }

    /// Waits until no other session holds the lock exclusively.
    pub(crate) async fn acquire_shared(connection: &mut PgConnection, name: &str) {
        Self::wait(connection, Self::ACQUIRE_SHARED, name).await;
    }

    /// Takes the lock exclusively if it is free, without waiting.
    pub(crate) async fn try_acquire(connection: &mut PgConnection, name: &str) -> bool {
        Self::answer(connection, Self::TRY_ACQUIRE, name).await
    }

    pub(crate) async fn release(connection: &mut PgConnection, name: &str) {
        Self::answer(connection, Self::RELEASE, name).await;
    }

    pub(crate) async fn release_shared(connection: &mut PgConnection, name: &str) {
        Self::answer(connection, Self::RELEASE_SHARED, name).await;
    }

    /// Runs a lock function that waits and answers nothing.
    async fn wait(connection: &mut PgConnection, statement: &'static str, name: &str) {
        sqlx::query(statement)
            .bind(name)
            .execute(connection)
            .await
            .expect("advisory lock call");
    }

    /// Runs a lock function that answers whether it took or released the lock.
    async fn answer(connection: &mut PgConnection, statement: &'static str, name: &str) -> bool {
        sqlx::query_scalar(statement)
            .bind(name)
            .fetch_one(connection)
            .await
            .expect("advisory lock call")
    }
}
