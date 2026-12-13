use crisol_core::{ExternalIdentifier, FieldValues, Value};
use crisol_module_base::services::ConfigParameters;
use crisol_module_sms::models::SmsState;
use crisol_module_sms::services::SmsSendingLimit;
use crisol_orm::OrmError;
use crisol_security::{PermissionEngine, UserContextLoader};
use serde_json::json;

use crate::support::SmsFixture;

#[tokio::test]
async fn the_composer_fills_the_number_and_renders_the_template_for_the_record() {
    let (_fixture, mut environment) = SmsFixture::create("sms_composer").await;
    let partner_id = SmsFixture::contact(&mut environment, "Ana", Some("987654321")).await;
    let model_id = environment
        .reference(&ExternalIdentifier::from_static("base.model_res_partner"))
        .await
        .unwrap();
    let template_id = environment
        .create(
            "sms.template",
            vec![
                FieldValues::new()
                    .with("name", "Greeting")
                    .with("model_id", model_id)
                    .with("body", "Hello {{ object.name }}!"),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let form = FieldValues::new()
        .with("composition_mode", "comment")
        .with("res_model", "res.partner")
        .with("res_id", partner_id)
        .with("number_field_name", "phone");
    let new_form = environment
        .onchange("sms.composer", form.clone(), None)
        .await
        .unwrap();
    assert_eq!(
        new_form.get("recipient_single_number_itf"),
        Some(&Value::from("987654321"))
    );
    assert_eq!(
        new_form.get("recipient_single_description"),
        Some(&Value::from("Ana"))
    );
    assert_eq!(
        new_form.get("recipient_single_valid"),
        Some(&Value::Boolean(true))
    );
    let changed = environment
        .onchange(
            "sms.composer",
            form.with("template_id", template_id),
            Some("template_id"),
        )
        .await
        .unwrap();
    assert_eq!(changed.get("body"), Some(&Value::from("Hello Ana!")));
}

#[tokio::test]
async fn a_number_changed_in_the_dialog_is_written_on_the_record() {
    let (_fixture, mut environment) = SmsFixture::create("sms_composer_number").await;
    ConfigParameters::set_str(&mut environment, "sms.provider", Some("log"))
        .await
        .unwrap();
    let partner_id = SmsFixture::contact(&mut environment, "Ana", Some("12")).await;
    let composer_id = SmsFixture::composer(&mut environment, partner_id, "Hi").await;
    environment
        .browse("sms.composer", vec![composer_id])
        .write(
            &mut environment,
            FieldValues::new().with("recipient_single_number_itf", "+51 912 345 678"),
        )
        .await
        .unwrap();
    environment
        .browse("sms.composer", vec![composer_id])
        .call(&mut environment, "action_send_sms", json!({}))
        .await
        .unwrap();
    let phone = environment
        .browse("res.partner", vec![partner_id])
        .read(&mut environment, &["phone"])
        .await
        .unwrap()[0]
        .get("phone")
        .cloned();
    assert_eq!(phone, Some(Value::from("+51 912 345 678")));
    let messages = SmsFixture::messages(&mut environment).await;
    assert_eq!(
        messages[0].get("number"),
        Some(&Value::from("+51912345678"))
    );
}

#[tokio::test]
async fn numbers_mode_sends_without_logging_and_needs_a_number() {
    let (_fixture, mut environment) = SmsFixture::create("sms_composer_numbers").await;
    let composer_id = environment
        .create(
            "sms.composer",
            vec![
                FieldValues::new()
                    .with("composition_mode", "numbers")
                    .with("numbers", "987654321, +32 485 11 22 33")
                    .with("body", "Promo"),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    environment
        .browse("sms.composer", vec![composer_id])
        .call(&mut environment, "action_send_sms", json!({}))
        .await
        .unwrap();
    let messages = SmsFixture::messages(&mut environment).await;
    let numbers: Vec<_> = messages
        .iter()
        .map(|message| {
            message
                .get("number")
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    assert_eq!(numbers, vec!["+51987654321", "+32485112233"]);
    assert!(
        messages
            .iter()
            .all(|message| message.get("mail_message_id").is_none_or(Value::is_null))
    );
    assert!(
        messages
            .iter()
            .all(|message| message.get("state").and_then(Value::as_text)
                == Some(SmsState::Outgoing.code()))
    );

    let empty = environment
        .create(
            "sms.composer",
            vec![
                FieldValues::new()
                    .with("composition_mode", "numbers")
                    .with("body", "Promo"),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let error = environment
        .browse("sms.composer", vec![empty])
        .call(&mut environment, "action_send_sms", json!({}))
        .await
        .unwrap_err();
    assert!(error.to_string().contains("no number"));
}

#[tokio::test]
async fn the_gateway_key_is_written_but_never_read_back() {
    let (_fixture, mut environment) = SmsFixture::create("sms_secret_setting").await;
    let saved = environment
        .create(
            "res.config.settings",
            vec![
                FieldValues::new()
                    .with("sms_http_url", "https://sms.example.com/send")
                    .with("sms_http_auth_header", "Authorization: Bearer gateway-key"),
            ],
        )
        .await
        .unwrap();
    saved
        .call(&mut environment, "execute", json!({}))
        .await
        .unwrap();
    let current = environment
        .browse("res.config.settings", vec![])
        .call(&mut environment, "default_get", json!({}))
        .await
        .unwrap();
    assert_eq!(current["sms_http_url"], "https://sms.example.com/send");
    assert!(
        current.get("sms_http_auth_header").is_none(),
        "the key never goes back to the form: {current}"
    );
    let resaved = environment
        .create(
            "res.config.settings",
            vec![FieldValues::new().with("sms_http_url", "https://sms.example.com/v2")],
        )
        .await
        .unwrap();
    resaved
        .call(&mut environment, "execute", json!({}))
        .await
        .unwrap();
    assert_eq!(
        ConfigParameters::get_str(&mut environment, "sms.http.auth_header")
            .await
            .unwrap()
            .as_deref(),
        Some("Authorization: Bearer gateway-key"),
        "saving the form with the key left blank keeps it"
    );
}

#[tokio::test]
async fn users_send_a_limited_number_of_sms_and_only_to_their_records() {
    let (fixture, mut environment) = SmsFixture::create("sms_sending_limit").await;
    let internal = environment
        .reference(&ExternalIdentifier::from_static("base.group_user"))
        .await
        .unwrap();
    let contacts = environment
        .reference(&ExternalIdentifier::from_static(
            "base.group_partner_manager",
        ))
        .await
        .unwrap();
    let ana = environment
        .create(
            "res.users",
            vec![
                FieldValues::new()
                    .with("name", "Ana")
                    .with("login", "ana")
                    .with("company_id", 1)
                    .with("company_ids", Value::Ids(vec![1]))
                    .with("group_ids", Value::Ids(vec![internal, contacts])),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let partner_id = SmsFixture::contact(&mut environment, "Luis", Some("987654321")).await;
    ConfigParameters::set_int(&mut environment, SmsSendingLimit::PARAMETER, Some(1))
        .await
        .unwrap();
    environment.commit().await.unwrap();

    let engine = PermissionEngine::new();
    let as_ana = async || {
        let mut environment = fixture.database.environment().await;
        let user = UserContextLoader::load(&mut environment, ana)
            .await
            .unwrap();
        let policy = engine.policy(&mut environment, &user).await.unwrap();
        user.enter(environment, policy)
    };
    let mut environment = as_ana().await;
    let to_numbers = environment
        .create(
            "sms.composer",
            vec![
                FieldValues::new()
                    .with("composition_mode", "numbers")
                    .with("numbers", "987654321")
                    .with("body", "Promo"),
            ],
        )
        .await;
    assert!(
        matches!(to_numbers, Err(OrmError::FieldAccessDenied { ref field, .. }) if field == "numbers"),
        "only administrators send to any number: {to_numbers:?}"
    );
    drop(environment);
    let on_contact = || {
        FieldValues::new()
            .with("composition_mode", "comment")
            .with("res_model", "res.partner")
            .with("res_id", partner_id)
            .with("number_field_name", "phone")
            .with("body", "Your order is ready")
    };
    for expected_ok in [true, false] {
        let mut environment = as_ana().await;
        let composer = environment
            .create("sms.composer", vec![on_contact()])
            .await
            .unwrap();
        let sent = composer
            .call(&mut environment, "action_send_sms", json!({}))
            .await;
        assert_eq!(sent.is_ok(), expected_ok, "{sent:?}");
        if sent.is_ok() {
            environment.commit().await.unwrap();
        } else {
            assert!(sent.unwrap_err().to_string().contains("limit of SMS"));
        }
    }
}
