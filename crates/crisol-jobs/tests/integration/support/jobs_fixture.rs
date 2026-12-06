use std::time::Duration;

use crisol_core::{FieldValues, Value};
use crisol_jobs::{ClaimedJob, JobClaimer, JobQueue, NewJob};
use crisol_module_base::BaseModule;
use crisol_orm::Environment;
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_testkit::TestDatabase;
use sqlx::Row;

use super::JobsTestModule;

/// A database with base and the test handlers.
pub struct JobsFixture {
    pub database: TestDatabase,
}

impl JobsFixture {
    pub const TEMPLATE: &'static str = "jobs_test";
    pub const WORKER: &'static str = "test-worker";
    pub const LEASE: Duration = Duration::from_secs(60);

    pub async fn new(label: &str) -> Self {
        let database = TestDatabase::installed_from_template(
            Self::TEMPLATE,
            label,
            &[&BaseModule, &JobsTestModule],
            &[JobsTestModule::NAME],
        )
        .await;
        Self { database }
    }

    pub async fn environment(&self) -> Environment {
        self.database.environment().await
    }

    /// Queues a job and commits.
    pub async fn enqueue(&self, job: NewJob) -> i64 {
        let mut environment = self.environment().await;
        let id = JobQueue::enqueue(&mut environment, job).await.unwrap();
        environment.commit().await.unwrap();
        id
    }

    /// Claims the next job and commits the claim.
    pub async fn claim(&self, lease: Duration) -> Option<ClaimedJob> {
        let mut environment = self.environment().await;
        let job = JobClaimer::claim(&mut environment, Self::WORKER, lease)
            .await
            .unwrap();
        environment.commit().await.unwrap();
        job
    }

    /// The fields of a record, read as the superuser.
    pub async fn read(&self, model: &str, id: i64, fields: &[&str]) -> FieldValues {
        let mut environment = self.environment().await;
        let records = environment
            .browse(model, vec![id])
            .read(&mut environment, fields)
            .await
            .unwrap();
        environment.rollback().await.unwrap();
        records.into_iter().next().unwrap()
    }

    pub async fn job_state(&self, id: i64) -> String {
        let job = self.read(JobQueue::MODEL, id, &["state"]).await;
        job.get("state")
            .and_then(Value::as_text)
            .unwrap()
            .to_owned()
    }

    /// Runs SQL and commits (tests only: values are formatted in).
    pub async fn execute(&self, sql: &str) {
        let mut environment = self.environment().await;
        environment
            .execute(SqlStatement::new(sql.to_owned(), SqlParameters::new()))
            .await
            .unwrap();
        environment.commit().await.unwrap();
    }

    /// The first column of the first row of a query, as an integer.
    pub async fn scalar(&self, sql: &str) -> i64 {
        let mut environment = self.environment().await;
        let rows = environment
            .fetch_all(SqlStatement::new(sql.to_owned(), SqlParameters::new()))
            .await
            .unwrap();
        environment.rollback().await.unwrap();
        rows[0].get(0)
    }

    pub async fn admin_id(&self) -> i64 {
        self.scalar(
            "SELECT res_id FROM ir_model_data WHERE module = 'base' AND name = 'user_admin'",
        )
        .await
    }
}
