use sqlx::PgConnection;

pub(crate) struct AdvisoryLock;

impl AdvisoryLock {
    const ACQUIRE: &'static str = "SELECT pg_advisory_lock(hashtextextended($1, 0))";
    const ACQUIRE_SHARED: &'static str = "SELECT pg_advisory_lock_shared(hashtextextended($1, 0))";
    const TRY_ACQUIRE: &'static str = "SELECT pg_try_advisory_lock(hashtextextended($1, 0))";
    const RELEASE: &'static str = "SELECT pg_advisory_unlock(hashtextextended($1, 0))";
    const RELEASE_SHARED: &'static str =
        "SELECT pg_advisory_unlock_shared(hashtextextended($1, 0))";

    pub(crate) async fn acquire(connection: &mut PgConnection, name: &str) {
        Self::wait(connection, Self::ACQUIRE, name).await;
    }

    pub(crate) async fn acquire_shared(connection: &mut PgConnection, name: &str) {
        Self::wait(connection, Self::ACQUIRE_SHARED, name).await;
    }

    pub(crate) async fn try_acquire(connection: &mut PgConnection, name: &str) -> bool {
        Self::answer(connection, Self::TRY_ACQUIRE, name).await
    }

    pub(crate) async fn release(connection: &mut PgConnection, name: &str) {
        Self::answer(connection, Self::RELEASE, name).await;
    }

    pub(crate) async fn release_shared(connection: &mut PgConnection, name: &str) {
        Self::answer(connection, Self::RELEASE_SHARED, name).await;
    }

    async fn wait(connection: &mut PgConnection, statement: &'static str, name: &str) {
        sqlx::query(statement)
            .bind(name)
            .execute(connection)
            .await
            .expect("advisory lock call");
    }

    async fn answer(connection: &mut PgConnection, statement: &'static str, name: &str) -> bool {
        sqlx::query_scalar(statement)
            .bind(name)
            .fetch_one(connection)
            .await
            .expect("advisory lock call")
    }
}
