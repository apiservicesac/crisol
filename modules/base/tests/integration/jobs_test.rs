use crisol_core::Value;
use crisol_jobs::{JobQueue, NewJob};
use crisol_module_base::BaseModule;
use crisol_module_base::jobs::Autovacuum;
use crisol_orm::Environment;
use crisol_orm::sql::{SqlParameters, SqlStatement};
use crisol_testkit::TestDatabase;
use sqlx::Row;

async fn state(environment: &mut Environment, job: i64) -> String {
    let jobs = environment
        .browse(JobQueue::MODEL, vec![job])
        .read(environment, &["state"])
        .await
        .unwrap();
    jobs[0]
        .get("state")
        .and_then(Value::as_text)
        .unwrap()
        .to_owned()
}

#[tokio::test]
async fn pending_jobs_can_be_cancelled_and_finished_ones_requeued() {
    let database = TestDatabase::with_modules("base_jobs_cancel_requeue", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let pending = JobQueue::enqueue(&mut environment, NewJob::new(Autovacuum::NAME))
        .await
        .unwrap();
    let running = JobQueue::enqueue(&mut environment, NewJob::new(Autovacuum::NAME))
        .await
        .unwrap();
    environment
        .execute(SqlStatement::new(
            format!("UPDATE crisol_job SET state = 'running', attempts = 1 WHERE id = {running}"),
            SqlParameters::new(),
        ))
        .await
        .unwrap();

    environment
        .browse(JobQueue::MODEL, vec![pending, running])
        .call(&mut environment, "action_cancel", serde_json::json!({}))
        .await
        .unwrap();
    assert_eq!(state(&mut environment, pending).await, "cancelled");
    assert_eq!(
        state(&mut environment, running).await,
        "running",
        "a running job cannot be cancelled"
    );

    environment
        .browse(JobQueue::MODEL, vec![pending, running])
        .call(&mut environment, "action_requeue", serde_json::json!({}))
        .await
        .unwrap();
    assert_eq!(state(&mut environment, pending).await, "pending");
    assert_eq!(state(&mut environment, running).await, "running");
}

#[tokio::test]
async fn automation_menus_open_their_actions_by_path() {
    let database = TestDatabase::with_modules("base_jobs_menus", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let rows = environment
        .fetch_all(SqlStatement::new(
            "SELECT menu_data.name, action.path, parent_data.name \
             FROM ir_ui_menu AS menu \
             JOIN ir_model_data AS menu_data ON menu_data.model = 'ir.ui.menu' AND menu_data.res_id = menu.id \
             JOIN ir_actions_act_window AS action ON action.id = menu.action_id \
             JOIN ir_model_data AS parent_data ON parent_data.model = 'ir.ui.menu' AND parent_data.res_id = menu.parent_id \
             WHERE menu_data.module = 'base' \
               AND menu_data.name IN ('menu_ir_cron_act', 'ir_cron_trigger_menu', 'menu_crisol_job') \
             ORDER BY menu.sequence"
                .to_owned(),
            SqlParameters::new(),
        ))
        .await
        .unwrap();
    let menus: Vec<(String, String, String)> = rows
        .iter()
        .map(|row| (row.get(0), row.get(1), row.get(2)))
        .collect();
    assert_eq!(
        menus,
        [
            (
                "menu_ir_cron_act".to_owned(),
                "crons".to_owned(),
                "menu_automation".to_owned()
            ),
            (
                "ir_cron_trigger_menu".to_owned(),
                "cron-triggers".to_owned(),
                "menu_automation".to_owned()
            ),
            (
                "menu_crisol_job".to_owned(),
                "jobs".to_owned(),
                "menu_automation".to_owned()
            ),
        ]
    );
}
