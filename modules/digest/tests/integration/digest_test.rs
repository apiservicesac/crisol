use std::collections::HashMap;

use chrono::{Duration, Utc};
use crisol_core::{ExternalIdentifier, FieldValues, Value};
use crisol_hooks::{JobHandler, JobRun, ModuleRoute, RouteRequest, RouteResponse};
use crisol_module_base::BaseModule;
use crisol_module_bus::BusModule;
use crisol_module_digest::DigestModule;
use crisol_module_digest::jobs::DigestSendJob;
use crisol_module_digest::routes::DigestUnsubscribeRoute;
use crisol_module_digest::services::{DigestSender, DigestUnsubscribeToken};
use crisol_module_mail::MailModule;
use crisol_orm::Environment;
use crisol_testkit::{SmtpCatcher, TestDatabase};
use crisol_transport::EgressPolicy;
use serde_json::json;

async fn database(label: &str, catcher: &SmtpCatcher) -> (TestDatabase, Environment) {
    let database = TestDatabase::with_modules(
        label,
        &[&BaseModule, &BusModule, &MailModule, &DigestModule],
    )
    .await;
    let mut environment = database.company_environment().await;
    environment
        .create(
            "ir.mail_server",
            vec![
                FieldValues::new()
                    .with("name", "Catcher")
                    .with("smtp_host", SmtpCatcher::HOST)
                    .with("smtp_port", i64::from(catcher.port))
                    .with("smtp_encryption", "none"),
            ],
        )
        .await
        .unwrap();
    environment
        .create(
            "ir.config_parameter",
            vec![
                FieldValues::new()
                    .with("key", "web.base.url")
                    .with("value", "https://erp.example.com"),
            ],
        )
        .await
        .unwrap();
    environment
        .browse("res.company", vec![1])
        .write(
            &mut environment,
            FieldValues::new().with("email", "info@company.example"),
        )
        .await
        .unwrap();
    (database, environment)
}

async fn digest(environment: &mut Environment) -> i64 {
    let digest = environment
        .reference(&ExternalIdentifier::from_static(
            "digest.digest_digest_default",
        ))
        .await
        .unwrap();
    let admin = environment
        .reference(&ExternalIdentifier::from_static("base.user_admin"))
        .await
        .unwrap();
    let partner = environment
        .browse("res.users", vec![admin])
        .read(environment, &["partner_id"])
        .await
        .unwrap()[0]
        .get("partner_id")
        .and_then(Value::as_integer)
        .unwrap();
    environment
        .browse("res.partner", vec![partner])
        .write(
            environment,
            FieldValues::new().with("email", "admin@company.example"),
        )
        .await
        .unwrap();
    environment
        .browse("res.users", vec![admin])
        .write(
            environment,
            FieldValues::new().with(
                "login_date",
                Value::DateTime(Utc::now() - Duration::hours(2)),
            ),
        )
        .await
        .unwrap();
    digest
}

fn job_run() -> JobRun {
    JobRun {
        job_id: 0,
        arguments: json!({}),
        attempt: 1,
        cron_id: None,
        last_call: None,
    }
}

fn unfolded(message: &str) -> String {
    message.replace("=\r\n", "").replace("=3D", "=")
}

#[tokio::test]
async fn digests_carry_the_figures_and_one_new_tip_each_time() {
    let catcher = SmtpCatcher::start().await;
    EgressPolicy::allow_private_networks();
    let (_database, mut environment) = database("digest_send", &catcher).await;
    let digest = digest(&mut environment).await;
    assert_eq!(
        DigestSender::send(&mut environment, digest).await.unwrap(),
        1
    );
    let first = unfolded(&catcher.messages()[0]);
    assert!(
        first.contains("To: admin@company.example") || first.contains("admin@company.example"),
        "{first}"
    );
    assert!(first.contains("Connected Users"), "{first}");
    assert!(first.contains("Last 7 Days"));
    assert!(
        first.contains("Mention people in messages"),
        "the first tip comes first"
    );
    assert!(first.contains("https://erp.example.com/digest/"));

    let next_run = environment
        .browse("digest.digest", vec![digest])
        .read(&mut environment, &["next_run_date"])
        .await
        .unwrap()[0]
        .get("next_run_date")
        .cloned();
    assert_eq!(
        next_run,
        Some(Value::Date(Utc::now().date_naive() + Duration::days(7))),
        "weekly"
    );

    DigestSender::send(&mut environment, digest).await.unwrap();
    let second = unfolded(&catcher.messages()[1]);
    assert!(
        second.contains("Plan your next steps"),
        "a tip is sent once per user"
    );
}

#[tokio::test]
async fn the_link_unsubscribes_its_user_only_with_the_right_token() {
    let catcher = SmtpCatcher::start().await;
    EgressPolicy::allow_private_networks();
    let (_database, mut environment) = database("digest_unsubscribe", &catcher).await;
    let digest = digest(&mut environment).await;
    let admin = environment
        .reference(&ExternalIdentifier::from_static("base.user_admin"))
        .await
        .unwrap();
    let request = |token: String| RouteRequest {
        query: HashMap::from([
            ("user_id".to_owned(), admin.to_string()),
            ("token".to_owned(), token),
        ]),
        path_parameters: HashMap::from([("id".to_owned(), digest.to_string())]),
        ..RouteRequest::default()
    };
    let refused = DigestUnsubscribeRoute
        .handle(&mut environment, &request("bad".to_owned()))
        .await
        .unwrap();
    assert!(matches!(refused, RouteResponse::Refused(_)));
    let token = DigestUnsubscribeToken::of(&mut environment, digest, admin)
        .await
        .unwrap();
    let answer = DigestUnsubscribeRoute
        .handle(&mut environment, &request(token))
        .await
        .unwrap();
    assert_eq!(answer, RouteResponse::Json(json!({"unsubscribed": true})));
    let users = environment
        .browse("digest.digest", vec![digest])
        .read(&mut environment, &["user_ids"])
        .await
        .unwrap();
    assert_eq!(users[0].get("user_ids"), Some(&Value::Ids(Vec::new())));
}

#[tokio::test]
async fn the_job_sends_only_the_active_digests_that_are_due() {
    let catcher = SmtpCatcher::start().await;
    EgressPolicy::allow_private_networks();
    let (_database, mut environment) = database("digest_job", &catcher).await;
    let digest = digest(&mut environment).await;
    let tomorrow = (Utc::now().date_naive() + Duration::days(1)).to_string();
    environment
        .browse("digest.digest", vec![digest])
        .write(
            &mut environment,
            FieldValues::new().with("next_run_date", Value::from(tomorrow.as_str())),
        )
        .await
        .unwrap();
    DigestSendJob
        .run(&mut environment, &job_run())
        .await
        .unwrap();
    assert!(catcher.messages().is_empty(), "not due yet");

    let today = Utc::now().date_naive().to_string();
    environment
        .browse("digest.digest", vec![digest])
        .write(
            &mut environment,
            FieldValues::new().with("next_run_date", Value::from(today.as_str())),
        )
        .await
        .unwrap();
    environment
        .browse("digest.digest", vec![digest])
        .call(&mut environment, "action_toggle_state", json!({}))
        .await
        .unwrap();
    DigestSendJob
        .run(&mut environment, &job_run())
        .await
        .unwrap();
    assert!(catcher.messages().is_empty(), "deactivated");

    environment
        .browse("digest.digest", vec![digest])
        .call(&mut environment, "action_toggle_state", json!({}))
        .await
        .unwrap();
    DigestSendJob
        .run(&mut environment, &job_run())
        .await
        .unwrap();
    assert_eq!(catcher.messages().len(), 1);
}
