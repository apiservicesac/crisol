use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use crisol_core::{FieldValues, Value};
use crisol_jobs::{CronInterval, CronScheduler, IntervalUnit, JobQueue, JobState};

use crate::support::{JobsFixture, JobsTestModule};

fn moment(year: i32, month: u32, day: u32, hour: u32, minute: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(year, month, day, hour, minute, 0)
        .unwrap()
}

#[test]
fn next_calls_skip_missed_ones_and_keep_the_rhythm() {
    let nextcall = moment(2026, 1, 31, 3, 0);
    let now = moment(2026, 3, 15, 10, 20);
    let cases = [
        (15, IntervalUnit::Minutes, moment(2026, 3, 15, 10, 30)),
        (2, IntervalUnit::Hours, moment(2026, 3, 15, 11, 0)),
        (1, IntervalUnit::Days, moment(2026, 3, 16, 3, 0)),
        (2, IntervalUnit::Weeks, moment(2026, 3, 28, 3, 0)),
        (1, IntervalUnit::Months, moment(2026, 3, 28, 3, 0)),
        (3, IntervalUnit::Months, moment(2026, 4, 30, 3, 0)),
    ];
    for (number, unit, expected) in cases {
        assert_eq!(
            CronInterval::new(number, unit).next_call(nextcall, now),
            expected,
            "every {number} {unit:?}"
        );
    }
    assert_eq!(
        CronInterval::new(1, IntervalUnit::Days).next_call(now, now),
        now + TimeDelta::days(1),
        "a call due now is moved a whole interval"
    );
    let future = now + TimeDelta::hours(1);
    assert_eq!(
        CronInterval::new(1, IntervalUnit::Days).next_call(future, now),
        future,
        "a call still to come stays"
    );
    assert!(IntervalUnit::from_name("fortnights").is_err());
}

/// A cron of the recording handler, due an hour ago, every day.
async fn create_cron(fixture: &JobsFixture, values: FieldValues) -> i64 {
    let mut environment = fixture.environment().await;
    let admin = fixture.admin_id().await;
    let mut record = FieldValues::new()
        .with("name", "Record a run")
        .with("handler", JobsTestModule::RECORD)
        .with("interval_number", 1)
        .with("interval_type", "days")
        .with("user_id", admin)
        .with(
            "nextcall",
            Value::DateTime(Utc::now() - TimeDelta::hours(1)),
        );
    for (field_name, value) in values.iter() {
        record.insert(field_name, value.clone());
    }
    let cron = environment
        .create(CronScheduler::MODEL, vec![record])
        .await
        .unwrap()
        .ids()[0];
    environment.commit().await.unwrap();
    cron
}

async fn enqueue_due(fixture: &JobsFixture) -> Vec<i64> {
    let mut environment = fixture.environment().await;
    let jobs = CronScheduler::enqueue_due(&mut environment).await.unwrap();
    environment.commit().await.unwrap();
    jobs
}

async fn nextcall(fixture: &JobsFixture, cron: i64) -> DateTime<Utc> {
    match fixture
        .read(CronScheduler::MODEL, cron, &["nextcall"])
        .await
        .get("nextcall")
    {
        Some(Value::DateTime(moment)) => *moment,
        other => panic!("nextcall is {other:?}"),
    }
}

#[tokio::test]
async fn due_crons_queue_one_job_and_move_their_next_call() {
    let fixture = JobsFixture::new("jobs_cron_due").await;
    let cron = create_cron(&fixture, FieldValues::new().with("priority", 3)).await;
    let before = nextcall(&fixture, cron).await;

    let jobs = enqueue_due(&fixture).await;
    assert_eq!(jobs.len(), 1);
    let job = fixture
        .read(
            JobQueue::MODEL,
            jobs[0],
            &[
                "name",
                "handler",
                "cron_id",
                "user_id",
                "priority",
                "max_attempts",
                "state",
            ],
        )
        .await;
    assert_eq!(
        job.get("name").and_then(Value::as_text),
        Some("Record a run")
    );
    assert_eq!(
        job.get("handler").and_then(Value::as_text),
        Some(JobsTestModule::RECORD)
    );
    assert_eq!(job.get("cron_id"), Some(&Value::Integer(cron)));
    assert_eq!(
        job.get("user_id"),
        Some(&Value::Integer(fixture.admin_id().await))
    );
    assert_eq!(job.get("priority"), Some(&Value::Integer(3)));
    assert_eq!(
        job.get("max_attempts"),
        Some(&Value::Integer(1)),
        "a cron's job is not retried"
    );
    assert_eq!(nextcall(&fixture, cron).await, before + TimeDelta::days(1));

    assert!(
        enqueue_due(&fixture).await.is_empty(),
        "nothing is due until the next call"
    );
    fixture
        .execute(&format!(
            "UPDATE ir_cron SET nextcall = now() - interval '1 minute' WHERE id = {cron}"
        ))
        .await;
    assert!(
        enqueue_due(&fixture).await.is_empty(),
        "a cron whose job has not run yet queues no other"
    );
    fixture
        .execute(&format!(
            "UPDATE ir_cron SET active = false WHERE id = {cron}"
        ))
        .await;
    fixture
        .execute(&format!(
            "UPDATE crisol_job SET state = 'done' WHERE cron_id = {cron}"
        ))
        .await;
    assert!(
        enqueue_due(&fixture).await.is_empty(),
        "inactive crons never run"
    );
}

#[tokio::test]
async fn triggers_run_a_cron_before_its_next_call() {
    let fixture = JobsFixture::new("jobs_cron_triggers").await;
    let later = Utc::now() + TimeDelta::days(3);
    let cron = create_cron(
        &fixture,
        FieldValues::new().with("nextcall", Value::DateTime(later)),
    )
    .await;
    let mut environment = fixture.environment().await;
    environment
        .create(
            "ir.cron.trigger",
            vec![
                FieldValues::new().with("cron_id", cron).with(
                    "call_at",
                    Value::DateTime(Utc::now() - TimeDelta::minutes(1)),
                ),
                FieldValues::new()
                    .with("cron_id", cron)
                    .with("call_at", Value::DateTime(Utc::now() + TimeDelta::hours(1))),
            ],
        )
        .await
        .unwrap();
    environment.commit().await.unwrap();

    assert_eq!(enqueue_due(&fixture).await.len(), 1);
    assert_eq!(
        fixture
            .scalar(&format!(
                "SELECT count(*) FROM ir_cron_trigger WHERE cron_id = {cron}"
            ))
            .await,
        1,
        "the trigger served is deleted, the later one stays"
    );
    let kept = nextcall(&fixture, cron).await;
    assert!(
        (kept - later).num_seconds().abs() < 1,
        "the next call stays"
    );
}

#[tokio::test]
async fn a_cron_locked_by_one_scheduler_is_skipped_by_another() {
    let fixture = JobsFixture::new("jobs_cron_two_schedulers").await;
    create_cron(&fixture, FieldValues::new()).await;

    let mut first = fixture.environment().await;
    assert_eq!(
        CronScheduler::enqueue_due(&mut first).await.unwrap().len(),
        1
    );
    let mut second = fixture.environment().await;
    assert!(
        CronScheduler::enqueue_due(&mut second)
            .await
            .unwrap()
            .is_empty(),
        "the cron being queued is skipped"
    );
    second.commit().await.unwrap();
    first.commit().await.unwrap();
    assert!(
        enqueue_due(&fixture).await.is_empty(),
        "and it is not queued twice"
    );
    assert_eq!(fixture.scalar("SELECT count(*) FROM crisol_job").await, 1);
}

#[tokio::test]
async fn run_manually_queues_a_job_once_even_for_an_inactive_cron() {
    let fixture = JobsFixture::new("jobs_cron_manual").await;
    let later = Utc::now() + TimeDelta::days(3);
    let cron = create_cron(
        &fixture,
        FieldValues::new()
            .with("active", false)
            .with("nextcall", Value::DateTime(later)),
    )
    .await;

    let mut clicking = fixture.environment().await;
    let job = CronScheduler::enqueue_now(&mut clicking, cron)
        .await
        .unwrap();
    let mut clicking_again = fixture.environment().await;
    let error = CronScheduler::enqueue_now(&mut clicking_again, cron)
        .await
        .unwrap_err();
    assert_eq!(error.to_string(), CronScheduler::ALREADY_RUNNING.source);
    clicking_again.rollback().await.unwrap();
    clicking.commit().await.unwrap();

    let mut clicking_again = fixture.environment().await;
    let error = CronScheduler::enqueue_now(&mut clicking_again, cron)
        .await
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        CronScheduler::ALREADY_RUNNING.source,
        "the cron's job is still pending"
    );
    clicking_again.rollback().await.unwrap();
    assert_eq!(fixture.job_state(job).await, JobState::Pending.as_str());
    let kept = nextcall(&fixture, cron).await;
    assert!(
        (kept - later).num_seconds().abs() < 1,
        "a next call to come stays"
    );
}
