use crisol_core::{FieldValues, Value};
use crisol_module_base::services::ConfigParameters;
use crisol_module_sms::models::SmsState;
use crisol_module_sms::services::{SmsFailure, SmsQueue};
use crisol_orm::SearchOptions;
use serde_json::json;

use crate::support::{GatewayCatcher, SmsFixture};

fn text<'a>(row: &'a FieldValues, field: &str) -> &'a str {
    row.get(field).and_then(Value::as_text).unwrap_or_default()
}

#[tokio::test]
async fn an_sms_to_a_contact_is_logged_queued_and_sent_through_the_gateway() {
    let gateway = GatewayCatcher::start(&[200]).await;
    let (_fixture, mut environment) = SmsFixture::create("sms_send").await;
    SmsFixture::use_http_gateway(&mut environment, &gateway.url).await;
    let partner_id = SmsFixture::contact(&mut environment, "Ana", Some("987 654 321")).await;
    let composer_id =
        SmsFixture::composer(&mut environment, partner_id, "Your order is ready").await;
    let answer = environment
        .browse("sms.composer", vec![composer_id])
        .call(&mut environment, "action_send_sms", json!({}))
        .await
        .unwrap();
    assert_eq!(answer["tag"], "display_notification");

    let messages = SmsFixture::messages(&mut environment).await;
    assert_eq!(messages.len(), 1);
    assert_eq!(text(&messages[0], "number"), "+51987654321");
    assert_eq!(text(&messages[0], "state"), SmsState::Outgoing.code());
    let message_id = messages[0]
        .get("mail_message_id")
        .and_then(Value::as_integer)
        .unwrap();
    let chatter = environment
        .browse("mail.message", vec![message_id])
        .read(
            &mut environment,
            &["message_type", "body", "model", "res_id"],
        )
        .await
        .unwrap();
    assert_eq!(text(&chatter[0], "message_type"), "sms");
    assert_eq!(text(&chatter[0], "body"), "<p>Your order is ready</p>");
    assert_eq!(chatter[0].get("res_id"), Some(&Value::Integer(partner_id)));
    let triggers = environment
        .search_count(
            "ir.cron.trigger",
            &crisol_core::DomainParser::parse(&json!([])).unwrap(),
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert!(triggers >= 1, "the queue is woken up");

    assert_eq!(SmsQueue::process(&mut environment).await.unwrap(), 1);
    let bodies = gateway.bodies();
    assert_eq!(
        bodies,
        vec![
            json!({"phone": "+51987654321", "message": "Your order is ready", "sender": "Crisol"})
        ]
    );
    assert!(gateway.requests()[0].contains("Authorization: Bearer test-token\r\n"));
    let messages = SmsFixture::messages(&mut environment).await;
    assert_eq!(text(&messages[0], "state"), SmsState::Pending.code());
    assert_eq!(messages[0].get("to_delete"), Some(&Value::Boolean(true)));
    let notifications = SmsFixture::notifications(&mut environment).await;
    assert_eq!(text(&notifications[0], "notification_status"), "pending");
    assert_eq!(
        notifications[0].get("res_partner_id"),
        Some(&Value::Integer(partner_id))
    );
    assert_eq!(text(&notifications[0], "sms_number"), "+51987654321");
}

#[tokio::test]
async fn temporary_failures_are_retried_and_refusals_fail_at_once() {
    let gateway = GatewayCatcher::start(&[503, 503, 503]).await;
    let (_fixture, mut environment) = SmsFixture::create("sms_retry").await;
    SmsFixture::use_http_gateway(&mut environment, &gateway.url).await;
    let partner_id = SmsFixture::contact(&mut environment, "Ana", Some("987654321")).await;
    let composer_id = SmsFixture::composer(&mut environment, partner_id, "Hi").await;
    environment
        .browse("sms.composer", vec![composer_id])
        .call(&mut environment, "action_send_sms", json!({}))
        .await
        .unwrap();
    let sms_id = SmsFixture::messages(&mut environment).await[0]
        .get("id")
        .and_then(Value::as_integer)
        .unwrap();
    SmsQueue::send(&mut environment, &[sms_id]).await.unwrap();
    let after_first = &SmsFixture::messages(&mut environment).await[0];
    assert_eq!(text(after_first, "state"), SmsState::Outgoing.code());
    assert_eq!(after_first.get("retry_count"), Some(&Value::Integer(1)));
    assert!(text(after_first, "failure_reason").contains("503"));
    assert_eq!(
        SmsQueue::process(&mut environment).await.unwrap(),
        0,
        "a retry waits for its scheduled date"
    );
    SmsQueue::send(&mut environment, &[sms_id]).await.unwrap();
    SmsQueue::send(&mut environment, &[sms_id]).await.unwrap();
    let given_up = &SmsFixture::messages(&mut environment).await[0];
    assert_eq!(text(given_up, "state"), SmsState::Error.code());
    assert_eq!(text(given_up, "failure_type"), SmsFailure::SERVER);
    let notification = &SmsFixture::notifications(&mut environment).await[0];
    assert_eq!(text(notification, "notification_status"), "exception");

    environment
        .browse("sms.sms", vec![sms_id])
        .call(&mut environment, "action_set_outgoing", json!({}))
        .await
        .unwrap();
    let requeued = &SmsFixture::messages(&mut environment).await[0];
    assert_eq!(text(requeued, "state"), SmsState::Outgoing.code());
    assert_eq!(requeued.get("retry_count"), Some(&Value::Integer(0)));
    environment
        .browse("sms.sms", vec![sms_id])
        .call(&mut environment, "action_set_canceled", json!({}))
        .await
        .unwrap();
    assert_eq!(
        text(&SmsFixture::messages(&mut environment).await[0], "state"),
        SmsState::Canceled.code()
    );

    let refusing = GatewayCatcher::start(&[400]).await;
    SmsFixture::use_http_gateway(&mut environment, &refusing.url).await;
    let composer_id = SmsFixture::composer(&mut environment, partner_id, "Again").await;
    environment
        .browse("sms.composer", vec![composer_id])
        .call(&mut environment, "action_send_sms", json!({}))
        .await
        .unwrap();
    SmsQueue::process(&mut environment).await.unwrap();
    let refused = &SmsFixture::messages(&mut environment).await[1];
    assert_eq!(text(refused, "state"), SmsState::Error.code());
    assert!(text(refused, "failure_reason").contains("400: refused"));
}

#[tokio::test]
async fn without_a_provider_or_a_number_messages_fail_with_their_reasons() {
    let (_fixture, mut environment) = SmsFixture::create("sms_failures").await;
    let partner_id = SmsFixture::contact(&mut environment, "Bob", None).await;
    let composer_id = SmsFixture::composer(&mut environment, partner_id, "Hi").await;
    environment
        .browse("sms.composer", vec![composer_id])
        .call(&mut environment, "action_send_sms", json!({}))
        .await
        .unwrap();
    let missing = &SmsFixture::messages(&mut environment).await[0];
    assert_eq!(text(missing, "state"), SmsState::Error.code());
    assert_eq!(text(missing, "failure_type"), SmsFailure::NUMBER_MISSING);
    assert_eq!(
        text(
            &SmsFixture::notifications(&mut environment).await[0],
            "notification_status"
        ),
        "exception"
    );

    let with_phone = SmsFixture::contact(&mut environment, "Carla", Some("987654321")).await;
    let composer_id = SmsFixture::composer(&mut environment, with_phone, "Hi").await;
    environment
        .browse("sms.composer", vec![composer_id])
        .call(&mut environment, "action_send_sms", json!({}))
        .await
        .unwrap();
    SmsQueue::process(&mut environment).await.unwrap();
    let unconfigured = &SmsFixture::messages(&mut environment).await[1];
    assert_eq!(text(unconfigured, "failure_type"), SmsFailure::ACCOUNT);

    ConfigParameters::set_str(&mut environment, "sms.provider", Some("log"))
        .await
        .unwrap();
    environment
        .browse(
            "sms.sms",
            vec![unconfigured.get("id").and_then(Value::as_integer).unwrap()],
        )
        .call(&mut environment, "action_set_outgoing", json!({}))
        .await
        .unwrap();
    SmsQueue::process(&mut environment).await.unwrap();
    assert_eq!(
        text(&SmsFixture::messages(&mut environment).await[1], "state"),
        SmsState::Pending.code(),
        "the log only provider takes every message"
    );
}
