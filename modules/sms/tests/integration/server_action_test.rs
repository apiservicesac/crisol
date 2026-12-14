use crisol_core::{ExternalIdentifier, FieldValues, Value};
use crisol_orm::{Environment, SearchOptions};
use serde_json::json;

use crate::support::SmsFixture;

async fn run_sms_action(environment: &mut Environment, template: i64, method: &str, ids: &[i64]) {
    let model = environment
        .reference(&ExternalIdentifier::from_static("base.model_res_partner"))
        .await
        .unwrap();
    let action = environment
        .create(
            "ir.actions.server",
            vec![
                FieldValues::new()
                    .with("name", "Remind by SMS")
                    .with("model_id", model)
                    .with("state", "sms")
                    .with("sms_template_id", template)
                    .with("sms_method", method),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    environment
        .browse("ir.actions.server", vec![action])
        .call(
            environment,
            "run",
            json!({ "active_model": "res.partner", "active_ids": ids }),
        )
        .await
        .unwrap();
}

async fn bodies(
    environment: &mut Environment,
    model: &str,
    domain: serde_json::Value,
    field: &str,
) -> Vec<Value> {
    environment
        .search_read(
            model,
            &crisol_core::DomainParser::parse(&domain).unwrap(),
            &[field],
            &SearchOptions::new(),
        )
        .await
        .unwrap()
        .iter()
        .filter_map(|row| row.get(field).cloned())
        .collect()
}

#[tokio::test]
async fn sms_actions_send_with_or_without_a_note() {
    let (_fixture, mut environment) = SmsFixture::create("sms_server_action").await;
    let ana = SmsFixture::contact(&mut environment, "Ana", Some("987654321")).await;
    let model = environment
        .reference(&ExternalIdentifier::from_static("base.model_res_partner"))
        .await
        .unwrap();
    let template = environment
        .create(
            "sms.template",
            vec![
                FieldValues::new()
                    .with("name", "Reminder")
                    .with("model_id", model)
                    .with("body", "Hello {{ object.name }}, your order is ready"),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let text = Value::from("Hello Ana, your order is ready");

    run_sms_action(&mut environment, template, "sms", &[ana]).await;
    assert_eq!(
        bodies(&mut environment, "sms.sms", json!([]), "body").await,
        vec![text.clone()]
    );
    let sms_messages = json!([
        ["model", "=", "res.partner"],
        ["res_id", "=", ana],
        ["message_type", "=", "sms"]
    ]);
    assert!(
        bodies(
            &mut environment,
            "mail.message",
            sms_messages.clone(),
            "body"
        )
        .await
        .is_empty()
    );

    run_sms_action(&mut environment, template, "comment", &[ana]).await;
    assert_eq!(
        bodies(&mut environment, "sms.sms", json!([]), "body")
            .await
            .len(),
        2
    );
    assert_eq!(
        bodies(&mut environment, "mail.message", sms_messages, "body").await,
        vec![Value::from("<p>Hello Ana, your order is ready</p>")]
    );

    run_sms_action(&mut environment, template, "note", &[ana]).await;
    assert_eq!(
        bodies(&mut environment, "sms.sms", json!([]), "body")
            .await
            .len(),
        2,
        "a note sends nothing"
    );
}

#[tokio::test]
async fn sms_actions_skip_blacklisted_numbers() {
    let (_fixture, mut environment) = SmsFixture::create("sms_server_action_blacklist").await;
    let ana = SmsFixture::contact(&mut environment, "Ana", Some("987654321")).await;
    let luis = SmsFixture::contact(&mut environment, "Luis", Some("912345678")).await;
    let model = environment
        .reference(&ExternalIdentifier::from_static("base.model_res_partner"))
        .await
        .unwrap();
    let template = environment
        .create(
            "sms.template",
            vec![
                FieldValues::new()
                    .with("name", "Promotion")
                    .with("model_id", model)
                    .with("body", "Hola {{ object.name }}, hay ofertas"),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let sanitized = environment
        .browse("res.partner", vec![ana])
        .read(&mut environment, &["phone_sanitized"])
        .await
        .unwrap()[0]
        .get("phone_sanitized")
        .and_then(Value::as_text)
        .unwrap()
        .to_owned();
    environment
        .create(
            "phone.blacklist",
            vec![FieldValues::new().with("number", sanitized.as_str())],
        )
        .await
        .unwrap();
    run_sms_action(&mut environment, template, "sms", &[ana, luis]).await;
    assert_eq!(
        bodies(&mut environment, "sms.sms", json!([]), "body").await,
        vec![Value::from("Hola Luis, hay ofertas")]
    );
}
