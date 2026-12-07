use crisol_core::{FieldValues, Value};
use crisol_module_base::services::EgressPolicy;
use crisol_module_mail::services::MailQueue;
use crisol_orm::Environment;
use crisol_testkit::SmtpCatcher;
use serde_json::json;

use crate::support::MailFixture;

async fn queue_email(environment: &mut Environment, email_to: &str) -> i64 {
    environment
        .create(
            "mail.mail",
            vec![
                FieldValues::new()
                    .with("subject", "Quotation")
                    .with("body_html", "<p>Please find our offer.</p>")
                    .with("email_from", "\"Admin\" <admin@example.com>")
                    .with("email_to", email_to),
            ],
        )
        .await
        .unwrap()
        .ids()[0]
}

async fn state(
    fixture: &MailFixture,
    environment: &mut Environment,
    mail_id: i64,
) -> (String, i64) {
    let row = &fixture
        .search(
            environment,
            "mail.mail",
            json!([["id", "=", mail_id]]),
            &["state", "retry_count"],
        )
        .await[0];
    (
        row.get("state")
            .and_then(Value::as_text)
            .unwrap()
            .to_owned(),
        row.get("retry_count").and_then(Value::as_integer).unwrap(),
    )
}

#[tokio::test]
async fn the_queue_sends_notifications_and_wakes_its_scheduled_action() {
    let fixture = MailFixture::create("mail_queue_send").await;
    let catcher = SmtpCatcher::start().await;
    EgressPolicy::allow_private_networks();
    let mut environment = fixture.superuser().await;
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
    let (ana, _) = fixture.user(&mut environment, "ana", "email").await;
    let customer = fixture.partner(&mut environment, "Customer").await;
    let partner = fixture.partner(&mut environment, "Azure").await;
    environment
        .browse("res.partner", vec![partner])
        .call(
            &mut environment,
            "message_subscribe",
            json!({"partner_ids": [customer]}),
        )
        .await
        .unwrap();
    environment.commit().await.unwrap();

    let mut as_ana = fixture.as_user(ana).await;
    let message = as_ana
        .browse("res.partner", vec![partner])
        .call(
            &mut as_ana,
            "message_post",
            json!({"body": "<p>Your order is ready</p>", "subtype_xmlid": "mail.mt_comment"}),
        )
        .await
        .unwrap()
        .as_i64()
        .unwrap();
    let triggers = fixture
        .search(&mut as_ana, "ir.cron.trigger", json!([]), &["cron_id"])
        .await;
    assert_eq!(
        triggers.last().and_then(|row| row.get("cron_id")),
        Some(&Value::Integer(
            fixture
                .reference(&mut as_ana, "mail.ir_cron_mail_scheduler_action")
                .await
        )),
        "queuing an email triggers the queue's scheduled action"
    );
    assert_eq!(MailQueue::process(&mut as_ana).await.unwrap(), 1);
    let messages = catcher.messages();
    assert_eq!(messages.len(), 1);
    assert!(
        messages[0].contains("To: Customer <customer@example.com>"),
        "{}",
        messages[0]
    );
    assert!(
        messages[0].contains("From: ana <ana@example.com>"),
        "{}",
        messages[0]
    );
    assert!(messages[0].contains("Subject: Azure"), "{}", messages[0]);
    assert!(messages[0].contains("Your order is ready"));
    assert_eq!(
        fixture.notifications(&mut as_ana, message).await,
        vec![(customer, "email".to_owned(), "sent".to_owned(), true)]
    );
    assert!(
        fixture
            .search(
                &mut as_ana,
                "mail.mail",
                json!([["mail_message_id", "=", message]]),
                &["id"]
            )
            .await
            .is_empty(),
        "sent notification emails are deleted"
    );
}

#[tokio::test]
async fn temporary_failures_are_retried_and_permanent_ones_fail() {
    let fixture = MailFixture::create("mail_queue_retry").await;
    let catcher = SmtpCatcher::start().await;
    EgressPolicy::allow_private_networks();
    let mut environment = fixture.superuser().await;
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
    let retried = queue_email(&mut environment, "ana@example.com").await;
    let refused = queue_email(&mut environment, SmtpCatcher::REFUSED_RECIPIENT).await;

    catcher.set_failing(true);
    MailQueue::send(&mut environment, &[retried]).await.unwrap();
    assert_eq!(
        state(&fixture, &mut environment, retried).await,
        ("outgoing".to_owned(), 1)
    );
    catcher.set_failing(false);
    assert_eq!(
        MailQueue::process(&mut environment).await.unwrap(),
        1,
        "the retried email waits; only the other one is due"
    );
    assert_eq!(
        state(&fixture, &mut environment, refused).await,
        ("exception".to_owned(), 0)
    );
    catcher.set_failing(true);
    for attempt in 2..=MailQueue::MAX_RETRIES {
        MailQueue::send(&mut environment, &[retried]).await.unwrap();
        let expected = if attempt < MailQueue::MAX_RETRIES {
            "outgoing"
        } else {
            "exception"
        };
        assert_eq!(
            state(&fixture, &mut environment, retried).await,
            (expected.to_owned(), attempt)
        );
    }

    catcher.set_failing(false);
    environment
        .browse("mail.mail", vec![retried])
        .call(&mut environment, "mark_outgoing", json!({}))
        .await
        .unwrap();
    environment
        .browse("mail.mail", vec![retried])
        .call(&mut environment, "send", json!({}))
        .await
        .unwrap();
    assert_eq!(
        state(&fixture, &mut environment, retried).await,
        ("sent".to_owned(), 0)
    );
    assert_eq!(catcher.messages().len(), 1);
}
