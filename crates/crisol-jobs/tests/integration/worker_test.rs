use std::collections::BTreeSet;
use std::time::Duration;

use chrono::{TimeDelta, Utc};
use crisol_core::{FieldValues, Value};
use crisol_jobs::{Cron, Job, JobState, JobWorkerPool, NewJob, Shutdown};

use crate::support::{FailingJob, JobsFixture, JobsTestModule};

/// Waits until the query answers `expected`, for up to a minute: a busy
/// machine (the whole suite runs in parallel) may delay the workers.
async fn wait_for(fixture: &JobsFixture, sql: &str, expected: i64) {
    let deadline = std::time::Instant::now() + Duration::from_secs(60);
    while std::time::Instant::now() < deadline {
        if fixture.scalar(sql).await == expected {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("`{sql}` never answered {expected}");
}

#[tokio::test]
async fn a_successful_run_commits_its_work_with_the_job() {
    let fixture = JobsFixture::new("jobs_run_success").await;
    let job = fixture.enqueue(NewJob::new(JobsTestModule::RECORD)).await;
    let claimed = fixture.claim(JobsFixture::LEASE).await.unwrap();

    let state = fixture
        .executor(JobsFixture::TIMEOUT)
        .execute(&claimed)
        .await
        .unwrap();
    assert_eq!(state, JobState::Done);
    assert_eq!(fixture.runs(job).await, 1);
    let record = fixture
        .read(
            Job::NAME,
            job,
            &["state", "date_done", "lease_expiration_date"],
        )
        .await;
    assert_eq!(record.get("state").and_then(Value::as_text), Some("done"));
    assert!(matches!(record.get("date_done"), Some(Value::DateTime(_))));
    assert_eq!(record.get("lease_expiration_date"), Some(&Value::Null));
}

#[tokio::test]
async fn a_failed_run_rolls_back_its_work_and_waits_for_its_retry() {
    let fixture = JobsFixture::new("jobs_run_failure").await;
    let job = fixture.enqueue(NewJob::new(JobsTestModule::FAIL)).await;
    let claimed = fixture.claim(JobsFixture::LEASE).await.unwrap();

    let state = fixture
        .executor(JobsFixture::TIMEOUT)
        .execute(&claimed)
        .await
        .unwrap();
    assert_eq!(state, JobState::Pending);
    assert_eq!(fixture.runs(job).await, 0, "the run was rolled back");
    let error = fixture.read(Job::NAME, job, &["error"]).await;
    assert!(
        error
            .get("error")
            .and_then(Value::as_text)
            .is_some_and(|error| error.contains(FailingJob::MESSAGE)),
        "{error:?}"
    );
}

#[tokio::test]
async fn jobs_run_as_their_user_with_their_permissions() {
    let fixture = JobsFixture::new("jobs_run_as_user").await;
    let admin = fixture.admin_id().await;
    let job = fixture
        .enqueue(
            NewJob::new(JobsTestModule::GUARDED)
                .run_as(admin)
                .max_attempts(1),
        )
        .await;
    let claimed = fixture.claim(JobsFixture::LEASE).await.unwrap();
    assert_eq!(claimed.user_id, Some(admin));

    let state = fixture
        .executor(JobsFixture::TIMEOUT)
        .execute(&claimed)
        .await
        .unwrap();
    assert_eq!(
        state,
        JobState::Failed,
        "the administrator has no permission on the test model"
    );
    let error = fixture.read(Job::NAME, job, &["error"]).await;
    assert!(
        error
            .get("error")
            .and_then(Value::as_text)
            .is_some_and(|error| error.contains(JobsTestModule::RUN_MODEL)),
        "{error:?}"
    );
}

#[tokio::test]
async fn a_run_longer_than_the_timeout_is_stopped_and_retried() {
    let fixture = JobsFixture::new("jobs_run_timeout").await;
    let job = fixture
        .enqueue(
            NewJob::new(JobsTestModule::SLEEP).arguments(serde_json::json!({"milliseconds": 5000})),
        )
        .await;
    let claimed = fixture.claim(JobsFixture::LEASE).await.unwrap();

    let started = std::time::Instant::now();
    let state = fixture
        .executor(Duration::from_millis(200))
        .execute(&claimed)
        .await
        .unwrap();
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "the run was stopped before the job's own five seconds"
    );
    assert_eq!(state, JobState::Pending);
    assert_eq!(fixture.runs(job).await, 0);
    let error = fixture.read(Job::NAME, job, &["error"]).await;
    assert!(
        error
            .get("error")
            .and_then(Value::as_text)
            .is_some_and(|error| error.contains("ran longer")),
        "{error:?}"
    );
}

#[tokio::test]
async fn two_worker_pools_run_every_job_exactly_once() {
    let fixture = JobsFixture::new("jobs_two_pools").await;
    let mut queued = BTreeSet::new();
    for _ in 0..30 {
        queued.insert(fixture.enqueue(NewJob::new(JobsTestModule::RECORD)).await);
    }
    let (stop, shutdown) = Shutdown::channel();
    let pools = [
        tokio::spawn(
            JobWorkerPool::new(fixture.runtime.clone(), fixture.settings(3)).run(shutdown.clone()),
        ),
        tokio::spawn(
            JobWorkerPool::new(fixture.runtime.clone(), fixture.settings(3)).run(shutdown),
        ),
    ];
    wait_for(
        &fixture,
        "SELECT count(*) FROM crisol_job WHERE state = 'done'",
        30,
    )
    .await;
    stop.send(true).unwrap();
    for pool in pools {
        pool.await.unwrap();
    }
    assert_eq!(
        fixture.scalar("SELECT count(*) FROM jobs_test_run").await,
        30
    );
    assert_eq!(
        fixture
            .scalar("SELECT count(DISTINCT job_id) FROM jobs_test_run")
            .await,
        30,
        "no job ran twice"
    );
}

#[tokio::test]
async fn shutdown_lets_the_running_job_finish() {
    let fixture = JobsFixture::new("jobs_shutdown").await;
    let job = fixture
        .enqueue(
            NewJob::new(JobsTestModule::SLEEP).arguments(serde_json::json!({"milliseconds": 500})),
        )
        .await;
    let (stop, shutdown) = Shutdown::channel();
    let pool = tokio::spawn(
        JobWorkerPool::new(fixture.runtime.clone(), fixture.settings(1)).run(shutdown),
    );
    wait_for(
        &fixture,
        &format!("SELECT count(*) FROM crisol_job WHERE id = {job} AND state = 'running'"),
        1,
    )
    .await;
    stop.send(true).unwrap();
    pool.await.unwrap();
    assert_eq!(fixture.job_state(job).await, "done");
    assert_eq!(fixture.runs(job).await, 1);

    let waiting = fixture.enqueue(NewJob::new(JobsTestModule::RECORD)).await;
    let (stop, shutdown) = Shutdown::channel();
    stop.send(true).unwrap();
    JobWorkerPool::new(fixture.runtime.clone(), fixture.settings(1))
        .run(shutdown)
        .await;
    assert_eq!(
        fixture.job_state(waiting).await,
        "pending",
        "a stopped pool claims nothing"
    );
}

#[tokio::test]
async fn crons_run_through_the_workers_and_record_their_outcome() {
    let fixture = JobsFixture::new("jobs_cron_outcome").await;
    let admin = fixture.admin_id().await;
    let mut environment = fixture.environment().await;
    let crons = environment
        .create(
            Cron::NAME,
            vec![
                FieldValues::new()
                    .with("name", "Fails, for a week now")
                    .with("handler", JobsTestModule::FAIL)
                    .with("user_id", admin)
                    .with("interval_type", "minutes")
                    .with("failure_count", 4)
                    .with(
                        "first_failure_date",
                        Value::DateTime(Utc::now() - TimeDelta::days(8)),
                    ),
                FieldValues::new()
                    .with("name", "Fails, since yesterday")
                    .with("handler", JobsTestModule::FAIL)
                    .with("user_id", admin)
                    .with("interval_type", "minutes")
                    .with("failure_count", 4)
                    .with(
                        "first_failure_date",
                        Value::DateTime(Utc::now() - TimeDelta::days(1)),
                    ),
                FieldValues::new()
                    .with("name", "Succeeds")
                    .with("handler", JobsTestModule::RECORD)
                    .with("user_id", admin)
                    .with("interval_type", "minutes")
                    .with("failure_count", 2)
                    .with(
                        "first_failure_date",
                        Value::DateTime(Utc::now() - TimeDelta::days(1)),
                    ),
            ],
        )
        .await
        .unwrap();
    environment.commit().await.unwrap();
    let [deactivated, failing, succeeding] = crons.ids() else {
        panic!("three crons")
    };

    let (stop, shutdown) = Shutdown::channel();
    let pool = tokio::spawn(
        JobWorkerPool::new(fixture.runtime.clone(), fixture.settings(2)).run(shutdown),
    );
    wait_for(
        &fixture,
        "SELECT count(*) FROM crisol_job WHERE state IN ('done', 'failed')",
        3,
    )
    .await;
    stop.send(true).unwrap();
    pool.await.unwrap();

    let fields = ["active", "failure_count", "first_failure_date", "lastcall"];
    let record = fixture.read(Cron::NAME, *deactivated, &fields).await;
    assert_eq!(
        record.get("active"),
        Some(&Value::Boolean(false)),
        "five failures over a week"
    );
    assert_eq!(record.get("failure_count"), Some(&Value::Integer(0)));
    assert_eq!(record.get("first_failure_date"), Some(&Value::Null));

    let record = fixture.read(Cron::NAME, *failing, &fields).await;
    assert_eq!(
        record.get("active"),
        Some(&Value::Boolean(true)),
        "not a week yet"
    );
    assert_eq!(record.get("failure_count"), Some(&Value::Integer(5)));

    let record = fixture.read(Cron::NAME, *succeeding, &fields).await;
    assert_eq!(record.get("failure_count"), Some(&Value::Integer(0)));
    assert_eq!(record.get("first_failure_date"), Some(&Value::Null));
    assert!(matches!(record.get("lastcall"), Some(Value::DateTime(_))));
}

#[tokio::test]
async fn a_panicking_handler_fails_its_job_and_the_worker_goes_on() {
    let fixture = JobsFixture::new("jobs_handler_panic").await;
    let panicking = fixture
        .enqueue(NewJob::new(JobsTestModule::PANIC).max_attempts(1))
        .await;
    let (stop, shutdown) = Shutdown::channel();
    let pool = tokio::spawn(
        JobWorkerPool::new(fixture.runtime.clone(), fixture.settings(1)).run(shutdown),
    );
    wait_for(
        &fixture,
        &format!("SELECT count(*) FROM crisol_job WHERE id = {panicking} AND state = 'failed'"),
        1,
    )
    .await;
    let after = fixture.enqueue(NewJob::new(JobsTestModule::RECORD)).await;
    wait_for(
        &fixture,
        &format!("SELECT count(*) FROM crisol_job WHERE id = {after} AND state = 'done'"),
        1,
    )
    .await;
    stop.send(true).unwrap();
    pool.await.unwrap();
    let error = fixture.read(Job::NAME, panicking, &["error"]).await;
    assert!(
        error
            .get("error")
            .and_then(Value::as_text)
            .is_some_and(|error| error.contains("The job handler stopped")),
        "{error:?}"
    );
}
