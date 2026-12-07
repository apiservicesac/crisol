use std::time::Duration;

use crisol_core::{FieldValues, Value};
use crisol_jobs::{
    ClaimedJob, JobClaimer, JobExecutor, JobQueue, JobRuntime, NewJob, WorkerSettings,
};
use crisol_module_base::BaseModule;
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{Environment, EnvironmentServices, RegistryHandle};
use crisol_security::PermissionEngine;
use crisol_testkit::TestDatabase;
use sqlx::Row;

use super::JobsTestModule;

/// A database with base and the test handlers, the scheduled actions base
/// ships switched off, and the runtime of its workers.
pub(crate) struct JobsFixture {
    pub database: TestDatabase,
    pub runtime: JobRuntime,
}

impl JobsFixture {
    pub(crate) const TEMPLATE: &'static str = "jobs_test";
    pub(crate) const WORKER: &'static str = "test-worker";
    pub(crate) const LEASE: Duration = Duration::from_secs(60);
    pub(crate) const TIMEOUT: Duration = Duration::from_secs(30);

    pub(crate) async fn new(label: &str) -> Self {
        let database = TestDatabase::installed_from_template(
            Self::TEMPLATE,
            label,
            &[&BaseModule, &JobsTestModule],
            &[JobsTestModule::NAME],
        )
        .await;
        let runtime = JobRuntime {
            pool: database.pool.clone(),
            registry: RegistryHandle::new(database.registry.clone()),
            permissions: PermissionEngine::new(),
            services: EnvironmentServices {
                attachment_store: None,
                pdf_engine: None,
                translator: None,
                language_loader: None,
            },
        };
        let fixture = Self { database, runtime };
        fixture.execute("UPDATE ir_cron SET active = false").await;
        fixture
    }

    pub(crate) async fn environment(&self) -> Environment {
        self.database.environment().await
    }

    /// Queues a job and commits.
    pub(crate) async fn enqueue(&self, job: NewJob) -> i64 {
        let mut environment = self.environment().await;
        let id = JobQueue::enqueue(&mut environment, job).await.unwrap();
        environment.commit().await.unwrap();
        id
    }

    /// Claims the next job and commits the claim.
    pub(crate) async fn claim(&self, lease: Duration) -> Option<ClaimedJob> {
        let mut environment = self.environment().await;
        let job = JobClaimer::claim(&mut environment, Self::WORKER, lease)
            .await
            .unwrap();
        environment.commit().await.unwrap();
        job
    }

    pub(crate) fn executor(&self, timeout: Duration) -> JobExecutor {
        JobExecutor::new(self.runtime.clone(), timeout)
    }

    /// Settings of fast workers for tests.
    pub(crate) fn settings(&self, concurrency: usize) -> WorkerSettings {
        let mut settings = WorkerSettings::new(Self::WORKER);
        settings.concurrency = concurrency;
        settings.poll_interval = Duration::from_millis(20);
        settings
    }

    /// The fields of a record, read as the superuser.
    pub(crate) async fn read(&self, model: &str, id: i64, fields: &[&str]) -> FieldValues {
        let mut environment = self.environment().await;
        let records = environment
            .browse(model, vec![id])
            .read(&mut environment, fields)
            .await
            .unwrap();
        environment.rollback().await.unwrap();
        records.into_iter().next().unwrap()
    }

    pub(crate) async fn job_state(&self, id: i64) -> String {
        let job = self.read(JobQueue::MODEL, id, &["state"]).await;
        job.get("state")
            .and_then(Value::as_text)
            .unwrap()
            .to_owned()
    }

    /// Committed runs of a job, one `jobs_test.run` row each.
    pub(crate) async fn runs(&self, job_id: i64) -> i64 {
        self.scalar(&format!(
            "SELECT count(*) FROM jobs_test_run WHERE job_id = {job_id}"
        ))
        .await
    }

    /// Runs SQL and commits (tests only: values are formatted in).
    pub(crate) async fn execute(&self, sql: &str) {
        let mut environment = self.environment().await;
        environment
            .execute(SqlStatement::new(sql.to_owned(), SqlParameters::new()))
            .await
            .unwrap();
        environment.commit().await.unwrap();
    }

    /// The first column of the first row of a query, as an integer.
    pub(crate) async fn scalar(&self, sql: &str) -> i64 {
        let mut environment = self.environment().await;
        let rows = environment
            .fetch_all(SqlStatement::new(sql.to_owned(), SqlParameters::new()))
            .await
            .unwrap();
        environment.rollback().await.unwrap();
        rows[0].get(0)
    }

    pub(crate) async fn admin_id(&self) -> i64 {
        self.scalar(
            "SELECT res_id FROM ir_model_data WHERE module = 'base' AND name = 'user_admin'",
        )
        .await
    }
}
