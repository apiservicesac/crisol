use std::collections::BTreeSet;
use std::time::Duration;

use crisol_core::Value;
use crisol_jobs::{
    ClaimedJob, Job, JobClaimer, JobFailure, JobOutcome, JobQueue, JobRecovery, JobState, NewJob,
    RetryPolicy,
};
use crisol_orm::Environment;

use crate::support::{FailingJob, JobsFixture, JobsTestModule};

#[tokio::test]
async fn jobs_become_visible_when_their_transaction_commits() {
    let fixture = JobsFixture::new("jobs_visibility").await;

    let mut queuing = fixture.environment().await;
    let job = JobQueue::enqueue(&mut queuing, NewJob::new(JobsTestModule::RECORD))
        .await
        .unwrap();
    assert!(
        fixture.claim(JobsFixture::LEASE).await.is_none(),
        "a worker cannot see a job before its transaction commits"
    );
    queuing.commit().await.unwrap();
    let claimed = fixture.claim(JobsFixture::LEASE).await.unwrap();
    assert_eq!(claimed.id, job);
    assert_eq!(claimed.attempt, 1);
    assert_eq!(fixture.job_state(job).await, "running");

    let mut rolled_back = fixture.environment().await;
    JobQueue::enqueue(&mut rolled_back, NewJob::new(JobsTestModule::RECORD))
        .await
        .unwrap();
    rolled_back.rollback().await.unwrap();
    assert!(
        fixture.claim(JobsFixture::LEASE).await.is_none(),
        "a job queued by a rolled back transaction never exists"
    );
}

#[tokio::test]
async fn only_registered_handlers_can_be_queued() {
    let fixture = JobsFixture::new("jobs_unknown_handler").await;
    let mut environment = fixture.environment().await;
    let error = JobQueue::enqueue(&mut environment, NewJob::new("jobs_test.unknown"))
        .await
        .unwrap_err();
    assert!(error.to_string().contains("jobs_test.unknown"), "{error}");
}

#[tokio::test]
async fn jobs_are_claimed_by_priority_then_date_and_never_before_their_date() {
    let fixture = JobsFixture::new("jobs_claim_order").await;
    let later = fixture
        .enqueue(
            NewJob::new(JobsTestModule::RECORD)
                .scheduled_at(chrono::Utc::now() + chrono::TimeDelta::hours(1)),
        )
        .await;
    let low = fixture
        .enqueue(NewJob::new(JobsTestModule::RECORD).priority(10))
        .await;
    let urgent = fixture
        .enqueue(NewJob::new(JobsTestModule::RECORD).priority(0))
        .await;

    assert_eq!(fixture.claim(JobsFixture::LEASE).await.unwrap().id, urgent);
    assert_eq!(fixture.claim(JobsFixture::LEASE).await.unwrap().id, low);
    assert!(fixture.claim(JobsFixture::LEASE).await.is_none());
    assert_eq!(fixture.job_state(later).await, "pending");
}

#[tokio::test]
async fn concurrent_workers_never_claim_the_same_job() {
    let fixture = JobsFixture::new("jobs_concurrent_claims").await;
    let mut queuing = fixture.environment().await;
    let mut queued = BTreeSet::new();
    for _ in 0..40 {
        queued.insert(
            JobQueue::enqueue(&mut queuing, NewJob::new(JobsTestModule::RECORD))
                .await
                .unwrap(),
        );
    }
    queuing.commit().await.unwrap();

    let mut workers = Vec::new();
    for worker in 0..4 {
        let pool = fixture.database.pool.clone();
        let registry = fixture.database.registry.clone();
        workers.push(tokio::spawn(async move {
            let mut claimed = Vec::new();
            loop {
                let mut environment = Environment::begin(registry.clone(), &pool).await.unwrap();
                let job = JobClaimer::claim(
                    &mut environment,
                    &format!("worker-{worker}"),
                    JobsFixture::LEASE,
                )
                .await
                .unwrap();
                environment.commit().await.unwrap();
                match job {
                    Some(job) => claimed.push(job.id),
                    None => return claimed,
                }
            }
        }));
    }
    let mut claimed = Vec::new();
    for worker in workers {
        claimed.extend(worker.await.unwrap());
    }
    let distinct: BTreeSet<i64> = claimed.iter().copied().collect();
    assert_eq!(claimed.len(), distinct.len(), "no job is claimed twice");
    assert_eq!(distinct, queued, "every job is claimed");
}

#[tokio::test]
async fn failed_runs_are_retried_later_until_the_last_attempt() {
    let fixture = JobsFixture::new("jobs_retries").await;
    let job = fixture
        .enqueue(NewJob::new(JobsTestModule::FAIL).max_attempts(3))
        .await;

    let mut last_claim = None;
    for attempt in 1..=3 {
        let claimed = fixture.claim(JobsFixture::LEASE).await.unwrap();
        assert_eq!((claimed.id, claimed.attempt), (job, attempt));
        last_claim = Some(claimed.clone());
        let mut environment = fixture.environment().await;
        let state = JobOutcome::fail(
            &mut environment,
            &claimed,
            &JobFailure::Handler(FailingJob::error()),
        )
        .await
        .unwrap();
        environment.commit().await.unwrap();
        if attempt < 3 {
            assert_eq!(state, JobState::Pending);
            let wait = fixture
                .scalar(&format!(
                    "SELECT extract(epoch FROM date_scheduled - write_date)::bigint \
                     FROM crisol_job WHERE id = {job}"
                ))
                .await;
            let delay = RetryPolicy::JOBS.delay(attempt).as_secs() as i64;
            assert!(
                (delay - 1..=delay + 1).contains(&wait),
                "waits {wait}s after attempt {attempt}"
            );
            assert!(
                fixture.claim(JobsFixture::LEASE).await.is_none(),
                "a retry waits for its date"
            );
            fixture
                .execute(&format!(
                    "UPDATE crisol_job SET date_scheduled = now() - interval '1 second' \
                     WHERE id = {job}"
                ))
                .await;
        } else {
            assert_eq!(state, JobState::Failed);
        }
    }
    let record = fixture
        .read(Job::NAME, job, &["state", "attempts", "error", "date_done"])
        .await;
    assert_eq!(record.get("state").and_then(Value::as_text), Some("failed"));
    assert_eq!(record.get("attempts"), Some(&Value::Integer(3)));
    assert_eq!(
        record.get("error").and_then(Value::as_text),
        Some(FailingJob::error().to_string().as_str())
    );
    assert!(matches!(record.get("date_done"), Some(Value::DateTime(_))));

    let outdated = ClaimedJob {
        attempt: 2,
        ..last_claim.unwrap()
    };
    let mut late = fixture.environment().await;
    assert_eq!(
        JobOutcome::fail(
            &mut late,
            &outdated,
            &JobFailure::Handler(FailingJob::error())
        )
        .await
        .unwrap(),
        JobState::Running,
        "an outdated claim changes nothing"
    );
}

#[test]
fn the_wait_between_attempts_doubles_up_to_an_hour() {
    let delays: Vec<u64> = (1..=9)
        .map(|attempt| RetryPolicy::JOBS.delay(attempt).as_secs())
        .collect();
    assert_eq!(delays, [30, 60, 120, 240, 480, 960, 1920, 3600, 3600]);
    assert_eq!(
        RetryPolicy::JOBS.delay(i64::MAX),
        RetryPolicy::JOBS.longest_delay()
    );
}

#[tokio::test]
async fn jobs_of_dead_workers_are_recovered_after_their_lease() {
    let fixture = JobsFixture::new("jobs_recovery").await;
    let retried = fixture.enqueue(NewJob::new(JobsTestModule::RECORD)).await;
    let claimed = fixture.claim(Duration::ZERO).await.unwrap();
    assert_eq!(claimed.id, retried);

    let mut living_worker = fixture.environment().await;
    assert!(
        JobOutcome::lock(&mut living_worker, &claimed)
            .await
            .unwrap()
    );
    let mut recovery = fixture.environment().await;
    assert!(
        JobRecovery::recover(&mut recovery)
            .await
            .unwrap()
            .is_empty(),
        "a job whose worker still holds it is left alone"
    );
    recovery.commit().await.unwrap();

    living_worker.rollback().await.unwrap();
    let mut recovery = fixture.environment().await;
    assert_eq!(
        JobRecovery::recover(&mut recovery).await.unwrap(),
        [retried]
    );
    recovery.commit().await.unwrap();
    assert_eq!(fixture.job_state(retried).await, "pending");

    let mut late_worker = fixture.environment().await;
    assert!(
        !JobOutcome::lock(&mut late_worker, &claimed).await.unwrap(),
        "the old claim is no longer valid"
    );
    late_worker.rollback().await.unwrap();

    let reclaimed = fixture.claim(Duration::ZERO).await.unwrap();
    assert_eq!((reclaimed.id, reclaimed.attempt), (retried, 2));
    fixture
        .execute(&format!(
            "UPDATE crisol_job SET max_attempts = 2 WHERE id = {retried}"
        ))
        .await;
    let mut recovery = fixture.environment().await;
    assert_eq!(
        JobRecovery::recover(&mut recovery).await.unwrap(),
        [retried]
    );
    recovery.commit().await.unwrap();
    assert_eq!(
        fixture.job_state(retried).await,
        "failed",
        "a job recovered after its last attempt fails"
    );
}

#[test]
fn a_policy_retries_until_its_last_attempt() {
    let policy = RetryPolicy::new(
        3,
        std::time::Duration::from_secs(300),
        std::time::Duration::from_secs(3600),
    );
    assert_eq!(policy.retry_after(1).map(|wait| wait.as_secs()), Some(300));
    assert_eq!(policy.retry_after(2).map(|wait| wait.as_secs()), Some(600));
    assert_eq!(policy.retry_after(3), None);
}
