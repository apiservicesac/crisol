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
