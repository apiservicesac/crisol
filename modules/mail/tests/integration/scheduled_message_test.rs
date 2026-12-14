use chrono::{Duration, Utc};
use crisol_core::{FieldValues, Value};
use serde_json::json;

use crate::support::MailFixture;

#[tokio::test]
async fn composed_messages_carry_a_copy_and_can_wait_for_their_time() {
    let fixture = MailFixture::create("mail_scheduled_message").await;
    let mut environment = fixture.superuser().await;
    let customer = fixture.partner(&mut environment, "Andina Textiles").await;
    let compose = |body: &str, scheduled: Option<chrono::DateTime<Utc>>| {
        let mut values = FieldValues::new()
            .with("model", "res.partner")
            .with("res_ids", format!("[{customer}]"))
            .with("body", body)
            .with("email_cc", "contabilidad@andina.example");
        if let Some(scheduled) = scheduled {
            values.insert("scheduled_date", Value::DateTime(scheduled));
        }
        values
    };
    let wizard = environment
        .create(
            "mail.compose.message",
            vec![compose("<p>Con copia</p>", None)],
        )
        .await
        .unwrap();
    wizard
        .call(&mut environment, "action_send_mail", json!({}))
        .await
        .unwrap();
    let mails = fixture
        .search(
            &mut environment,
            "mail.mail",
            json!([["email_cc", "=", "contabilidad@andina.example"]]),
            &["id"],
        )
        .await;
    assert_eq!(
        mails.len(),
        1,
        "a copy goes out even without other recipients"
    );
    let copied = fixture
        .search(
            &mut environment,
            "mail.message",
            json!([
                ["model", "=", "res.partner"],
                ["res_id", "=", customer],
                ["email_cc", "!=", false]
            ]),
            &["email_cc"],
        )
        .await;
    assert_eq!(
        copied[0].get("email_cc"),
        Some(&Value::from("contabilidad@andina.example"))
    );

    let later = Utc::now() + Duration::hours(2);
    let wizard = environment
        .create(
            "mail.compose.message",
            vec![compose("<p>Mañana temprano</p>", Some(later))],
        )
        .await
        .unwrap();
    wizard
        .call(&mut environment, "action_send_mail", json!({}))
        .await
        .unwrap();
    let posted_now = |messages: &[FieldValues], body: &str| {
        messages
            .iter()
            .any(|message| message.get("body") == Some(&Value::from(body)))
    };
    let messages = fixture
        .messages(&mut environment, "res.partner", customer)
        .await;
    assert!(!posted_now(&messages, "<p>Mañana temprano</p>"), "it waits");
    let chatter = environment
        .browse("res.partner", vec![customer])
        .call(&mut environment, "mail_thread_data", json!({}))
        .await
        .unwrap();
    let scheduled = chatter["scheduled_messages"].as_array().unwrap();
    assert_eq!(scheduled.len(), 1, "{chatter}");
    let scheduled_id = scheduled[0]["id"].as_i64().unwrap();

    environment
        .browse("mail.scheduled.message", vec![scheduled_id])
        .write(
            &mut environment,
            FieldValues::new().with(
                "scheduled_date",
                Value::DateTime(Utc::now() - Duration::minutes(1)),
            ),
        )
        .await
        .unwrap();
    let posted = crisol_module_mail::services::ScheduledMessages::post_due(&mut environment)
        .await
        .unwrap();
    assert_eq!(posted, 1);
    let messages = fixture
        .messages(&mut environment, "res.partner", customer)
        .await;
    assert!(posted_now(&messages, "<p>Mañana temprano</p>"));
    let left = fixture
        .search(
            &mut environment,
            "mail.scheduled.message",
            json!([]),
            &["id"],
        )
        .await;
    assert!(left.is_empty());

    let wizard = environment
        .create(
            "mail.compose.message",
            vec![compose("<p>Mejor ahora</p>", Some(later))],
        )
        .await
        .unwrap();
    wizard
        .call(&mut environment, "action_send_mail", json!({}))
        .await
        .unwrap();
    let pending = fixture
        .search(
            &mut environment,
            "mail.scheduled.message",
            json!([]),
            &["id"],
        )
        .await;
    let pending = pending[0].get("id").and_then(Value::as_integer).unwrap();
    environment
        .browse("mail.scheduled.message", vec![pending])
        .call(&mut environment, "post_message", json!({}))
        .await
        .unwrap();
    let messages = fixture
        .messages(&mut environment, "res.partner", customer)
        .await;
    assert!(posted_now(&messages, "<p>Mejor ahora</p>"));
}
