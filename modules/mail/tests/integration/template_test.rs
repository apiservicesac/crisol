use crisol_core::{FieldValues, Value};
use serde_json::json;

use crate::support::MailFixture;

#[tokio::test]
async fn templates_render_placeholders_for_the_record() {
    let fixture = MailFixture::create("mail_template_render").await;
    let mut admin = fixture.superuser().await;
    let administrator = fixture.reference(&mut admin, "base.user_admin").await;
    admin.rollback().await.unwrap();
    let mut environment = fixture
        .superuser()
        .await
        .with_context(|context| context.with_user(administrator));
    let partner = environment
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "Ana <b>& Co</b>")
                    .with("email", "ana@example.com")
                    .with("city", "Lima"),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let model_id = fixture
        .search(
            &mut environment,
            "ir.model",
            json!([["model", "=", "res.partner"]]),
            &["id"],
        )
        .await[0]
        .get("id")
        .and_then(Value::as_integer)
        .unwrap();
    let template = environment
        .create(
            "mail.template",
            vec![
                FieldValues::new()
                    .with("name", "Welcome")
                    .with("model_id", model_id)
                    .with("subject", "Welcome {{ object.name }} from {{ object.create_uid.name }}")
                    .with(
                        "body_html",
                        "<p>Hello <t t-out=\"object.name\"/> from <t t-out=\"object.city\"/>, <t t-out=\"object.company_id.name or ''\"/></p>",
                    )
                    .with("email_to", "{{ object.email }}")
                    .with("partner_to", "{{ object.id }}"),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let mail_id = environment
        .browse("mail.template", vec![template])
        .call(&mut environment, "send_mail", json!({"res_id": partner}))
        .await
        .unwrap()
        .as_i64()
        .unwrap();
    let mail = &environment
        .browse("mail.mail", vec![mail_id])
        .read(
            &mut environment,
            &[
                "subject",
                "body_html",
                "email_to",
                "recipient_ids",
                "model",
                "res_id",
            ],
        )
        .await
        .unwrap()[0];
    assert_eq!(
        mail.get("subject"),
        Some(&Value::from("Welcome Ana <b>& Co</b> from Administrator"))
    );
    assert_eq!(
        mail.get("body_html"),
        Some(&Value::from(
            "<p>Hello Ana &lt;b&gt;&amp; Co&lt;/b&gt; from Lima, </p>"
        )),
        "values are escaped in the body"
    );
    assert_eq!(mail.get("email_to"), Some(&Value::from("ana@example.com")));
    assert_eq!(mail.get("recipient_ids"), Some(&Value::Ids(vec![partner])));
    assert_eq!(mail.get("res_id"), Some(&Value::Integer(partner)));

    environment
        .browse("mail.template", vec![template])
        .write(
            &mut environment,
            FieldValues::new().with("subject", "{{ object.__class__ }}"),
        )
        .await
        .unwrap();
    assert!(
        environment
            .browse("mail.template", vec![template])
            .call(&mut environment, "send_mail", json!({"res_id": partner}))
            .await
            .is_err(),
        "anything but a field path is refused"
    );
}

#[tokio::test]
async fn templates_preview_for_a_record_and_send_from_the_actions_menu() {
    let fixture = MailFixture::create("mail_template_preview").await;
    let mut environment = fixture.superuser().await;
    let customer = environment
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "Andina Textiles")
                    .with("email", "andina@example.com"),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let model_id = environment
        .reference(&crisol_core::ExternalIdentifier::parse("base.model_res_partner").unwrap())
        .await
        .unwrap();
    let template = environment
        .create(
            "mail.template",
            vec![
                FieldValues::new()
                    .with("name", "Welcome")
                    .with("model_id", model_id)
                    .with("subject", "Welcome {{ object.name }}")
                    .with("email_to", "{{ object.email }}")
                    .with("partner_to", "{{ object.id }}")
                    .with("body_html", "<p>Dear <t t-out=\"object.name\"/></p>"),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let preview = environment
        .browse("mail.template", vec![template])
        .call(
            &mut environment,
            "preview",
            json!({ "res_id": customer, "lang": "en_US" }),
        )
        .await
        .unwrap();
    assert_eq!(preview["subject"], "Welcome Andina Textiles");
    assert_eq!(preview["email_to"], "andina@example.com");
    assert_eq!(preview["partners"], json!(["Andina Textiles"]));
    assert_eq!(preview["body"], "<p>Dear Andina Textiles</p>");
    let opened = environment
        .browse("mail.template", vec![template])
        .call(&mut environment, "action_open_preview", json!({}))
        .await
        .unwrap();
    assert_eq!(opened["tag"], "mail_template_preview");
    assert_eq!(opened["params"]["template_id"], template);

    environment
        .browse("mail.template", vec![template])
        .call(&mut environment, "create_action", json!({}))
        .await
        .unwrap();
    let action = environment
        .browse("mail.template", vec![template])
        .read(&mut environment, &["contextual_action_id"])
        .await
        .unwrap()[0]
        .get("contextual_action_id")
        .and_then(Value::as_integer)
        .expect("the template has its contextual action");
    let server_action = &environment
        .browse("ir.actions.server", vec![action])
        .read(
            &mut environment,
            &["state", "template_id", "binding_model_id"],
        )
        .await
        .unwrap()[0];
    assert_eq!(server_action.get("state"), Some(&Value::from("mail_post")));
    assert_eq!(
        server_action.get("template_id").and_then(Value::as_integer),
        Some(template)
    );
    assert_eq!(
        server_action
            .get("binding_model_id")
            .and_then(Value::as_integer),
        Some(model_id)
    );
    environment
        .browse("ir.actions.server", vec![action])
        .call(
            &mut environment,
            "run",
            json!({ "active_model": "res.partner", "active_ids": [customer] }),
        )
        .await
        .unwrap();
    let mails = fixture
        .search(
            &mut environment,
            "mail.mail",
            json!([["res_id", "=", customer], ["model", "=", "res.partner"]]),
            &["subject"],
        )
        .await;
    assert_eq!(
        mails[0].get("subject"),
        Some(&Value::from("Welcome Andina Textiles"))
    );

    environment
        .browse("mail.template", vec![template])
        .call(&mut environment, "unlink_action", json!({}))
        .await
        .unwrap();
    let left = environment
        .browse("mail.template", vec![template])
        .read(&mut environment, &["contextual_action_id"])
        .await
        .unwrap()[0]
        .get("contextual_action_id")
        .cloned();
    assert_eq!(left, Some(Value::Null));
}
