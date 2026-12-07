use std::time::Duration;

use crisol_core::{CrisolError, Value};
use crisol_jobs::{CronScheduler, JobClaimer, JobExecutor, JobRuntime, JobState};
use crisol_module_base::BaseModule;
use crisol_module_base::jobs::Autovacuum;
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_orm::{Environment, EnvironmentServices, JobHandler, JobRun, OrmError, RegistryHandle};
use crisol_security::PermissionEngine;
use crisol_testkit::TestDatabase;
use sqlx::Row;

async fn execute(environment: &mut Environment, sql: &str) {
    environment
        .execute(SqlStatement::new(sql.to_owned(), SqlParameters::new()))
        .await
        .unwrap();
}

async fn count(environment: &mut Environment, sql: &str) -> i64 {
    let rows = environment
        .fetch_all(SqlStatement::new(sql.to_owned(), SqlParameters::new()))
        .await
        .unwrap();
    rows[0].get(0)
}

#[tokio::test]
async fn the_daily_autovacuum_ships_as_a_scheduled_action() {
    let database = TestDatabase::with_modules("base_autovacuum_cron", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let cron_id = count(
        &mut environment,
        "SELECT res_id FROM ir_model_data WHERE module = 'base' AND name = 'autovacuum_job'",
    )
    .await;
    let crons = environment
        .browse("ir.cron", vec![cron_id])
        .read(
            &mut environment,
            &[
                "name",
                "handler",
                "interval_number",
                "interval_type",
                "priority",
                "active",
                "user_id",
            ],
        )
        .await
        .unwrap();
    let cron = &crons[0];
    assert_eq!(
        cron.get("name").and_then(Value::as_text),
        Some("Base: Auto-vacuum internal data")
    );
    assert_eq!(
        cron.get("handler").and_then(Value::as_text),
        Some(Autovacuum::NAME)
    );
    assert_eq!(cron.get("interval_number"), Some(&Value::Integer(1)));
    assert_eq!(
        cron.get("interval_type").and_then(Value::as_text),
        Some("days")
    );
    assert_eq!(cron.get("priority"), Some(&Value::Integer(3)));
    assert_eq!(cron.get("active"), Some(&Value::Boolean(true)));
    assert!(cron.get("user_id").and_then(Value::as_integer).is_some());
}

#[tokio::test]
async fn autovacuum_deletes_what_is_no_longer_needed() {
    let database = TestDatabase::with_modules("base_autovacuum_cleanup", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let admin = count(
        &mut environment,
        "SELECT res_id FROM ir_model_data WHERE module = 'base' AND name = 'user_admin'",
    )
    .await;
    let expired = "a".repeat(64);
    let live = "b".repeat(64);
    for statement in [
        format!(
            "INSERT INTO auth_session (token_hash, user_id, expires_at) VALUES \
             ('{expired}', {admin}, now() - interval '1 day'), ('{live}', {admin}, now() + interval '1 day')"
        ),
        format!(
            "INSERT INTO res_device (session_identifier, user_id, platform, revoked) VALUES \
             ('{}', {admin}, 'linux', false), ('{}', {admin}, 'linux', false)",
            &expired[..32],
            &live[..32]
        ),
        format!(
            "INSERT INTO res_device_log (session_identifier, user_id, platform, browser, ip_address, last_activity, revoked) VALUES \
             ('{live32}', {admin}, 'linux', 'firefox', '10.0.0.1', now() - interval '2 hours', false), \
             ('{live32}', {admin}, 'linux', 'firefox', '10.0.0.1', now() - interval '1 hour', false), \
             ('{live32}', {admin}, 'linux', 'firefox', '10.0.0.2', now() - interval '3 hours', false)",
            live32 = &live[..32]
        ),
        format!(
            "INSERT INTO res_users_log (create_uid, create_date) VALUES \
             ({admin}, now() - interval '2 days'), ({admin}, now() - interval '1 day')"
        ),
        format!(
            "INSERT INTO res_users_apikeys (name, user_id, \"index\", key, expiration_date) VALUES \
             ('old', {admin}, 'aaaaaaaa', 'x', now() - interval '1 day'), \
             ('current', {admin}, 'bbbbbbbb', 'y', now() + interval '1 day'), \
             ('forever', {admin}, 'cccccccc', 'z', NULL)"
        ),
        "INSERT INTO ir_cron (name, handler, user_id, interval_number, interval_type, nextcall, active, priority, failure_count) \
         SELECT '{\"en_US\": \"Off\"}', 'base.autovacuum', id, 1, 'days', now(), false, 5, 0 FROM res_users LIMIT 1"
            .to_owned(),
        "INSERT INTO ir_cron_trigger (cron_id, call_at) \
         SELECT id, now() - interval '8 days' FROM ir_cron WHERE NOT active"
            .to_owned(),
        "INSERT INTO crisol_job (name, handler, state, priority, date_scheduled, attempts, max_attempts, write_date) VALUES \
         ('old', 'base.autovacuum', 'done', 10, now(), 1, 5, now() - interval '40 days'), \
         ('recent', 'base.autovacuum', 'done', 10, now(), 1, 5, now() - interval '1 day'), \
         ('old failure', 'base.autovacuum', 'failed', 10, now(), 5, 5, now() - interval '40 days'), \
         ('cancelled', 'base.autovacuum', 'cancelled', 10, now(), 0, 5, now() - interval '40 days')"
            .to_owned(),
        "INSERT INTO res_config_settings (company_id, write_date) \
         SELECT id, now() - interval '2 hours' FROM res_company LIMIT 1"
            .to_owned(),
    ] {
        execute(&mut environment, &statement).await;
    }

    let run = JobRun {
        job_id: 0,
        arguments: serde_json::json!({}),
        attempt: 1,
        cron_id: None,
        last_call: None,
    };
    Autovacuum.run(&mut environment, &run).await.unwrap();

    assert_eq!(
        count(&mut environment, "SELECT count(*) FROM auth_session").await,
        1
    );
    assert_eq!(
        count(
            &mut environment,
            "SELECT count(*) FROM res_device WHERE revoked"
        )
        .await,
        1,
        "the device of the expired session is revoked"
    );
    assert_eq!(
        count(&mut environment, "SELECT count(*) FROM res_device_log").await,
        2,
        "the last entry of each address stays"
    );
    assert_eq!(
        count(&mut environment, "SELECT count(*) FROM res_users_log").await,
        1
    );
    assert_eq!(
        count(&mut environment, "SELECT count(*) FROM res_users_apikeys").await,
        2
    );
    assert_eq!(
        count(&mut environment, "SELECT count(*) FROM ir_cron_trigger").await,
        0
    );
    assert_eq!(
        count(&mut environment, "SELECT count(*) FROM crisol_job").await,
        2,
        "recent and failed jobs stay"
    );
    assert_eq!(
        count(&mut environment, "SELECT count(*) FROM res_config_settings").await,
        0
    );
}

#[tokio::test]
async fn run_manually_queues_the_job_a_worker_runs() {
    let database = TestDatabase::with_modules("base_cron_run_manually", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let cron_id = count(
        &mut environment,
        "SELECT res_id FROM ir_model_data WHERE module = 'base' AND name = 'autovacuum_job'",
    )
    .await;
    let cron = environment.browse("ir.cron", vec![cron_id]);
    cron.call(
        &mut environment,
        "method_direct_trigger",
        serde_json::json!({}),
    )
    .await
    .unwrap();
    let error = cron
        .call(
            &mut environment,
            "method_direct_trigger",
            serde_json::json!({}),
        )
        .await
        .unwrap_err();
    assert!(
        matches!(&error, OrmError::Core(CrisolError::Validation(message)) if message == CronScheduler::ALREADY_RUNNING.source),
        "{error}"
    );
    environment.rollback().await.unwrap();

    let mut environment = database.environment().await;
    let cron = environment.browse("ir.cron", vec![cron_id]);
    cron.call(
        &mut environment,
        "method_direct_trigger",
        serde_json::json!({}),
    )
    .await
    .unwrap();
    environment.commit().await.unwrap();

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
    let mut claiming = database.environment().await;
    let job = JobClaimer::claim(&mut claiming, "test", Duration::from_secs(60))
        .await
        .unwrap()
        .unwrap();
    claiming.commit().await.unwrap();
    assert_eq!(job.cron_id, Some(cron_id));
    assert_eq!(job.handler, Autovacuum::NAME);
    let state = JobExecutor::new(runtime, Duration::from_secs(60))
        .execute(&job)
        .await
        .unwrap();
    assert_eq!(state, JobState::Done);

    let mut environment = database.environment().await;
    assert_eq!(
        count(
            &mut environment,
            &format!("SELECT count(*) FROM ir_cron WHERE id = {cron_id} AND lastcall IS NOT NULL")
        )
        .await,
        1
    );
}
