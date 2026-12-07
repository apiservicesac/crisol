use crisol_core::FieldValues;
use crisol_module_base::BaseModule;
use crisol_module_base::services::MailServerSettings;
use crisol_orm::Environment;
use crisol_testkit::{SmtpCatcher, TestDatabase};
use crisol_transport::{EgressPolicy, OutgoingEmail, SmtpDelivery};
use serde_json::json;

async fn mail_server(environment: &mut Environment, port: u16) -> i64 {
    environment
        .create(
            "ir.mail_server",
            vec![
                FieldValues::new()
                    .with("name", "Catcher")
                    .with("smtp_host", SmtpCatcher::HOST)
                    .with("smtp_port", i64::from(port))
                    .with("smtp_encryption", "none"),
            ],
        )
        .await
        .unwrap()
        .ids()[0]
}

#[tokio::test]
async fn test_connection_answers_a_notification_or_the_failure() {
    let database = TestDatabase::with_modules("base_mail_server_test", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let catcher = SmtpCatcher::start().await;
    EgressPolicy::allow_private_networks();
    let working = mail_server(&mut environment, catcher.port).await;
    let answer = environment
        .browse("ir.mail_server", vec![working])
        .call(&mut environment, "test_smtp_connection", json!({}))
        .await
        .unwrap();
    assert_eq!(answer["tag"], "display_notification");
    assert_eq!(answer["params"]["message"], "Connection Test Successful!");

    let closed_port = {
        let listener = std::net::TcpListener::bind((SmtpCatcher::HOST, 0)).unwrap();
        listener.local_addr().unwrap().port()
    };
    let broken = mail_server(&mut environment, closed_port).await;
    let failure = environment
        .browse("ir.mail_server", vec![broken])
        .call(&mut environment, "test_smtp_connection", json!({}))
        .await;
    assert!(
        failure.is_err(),
        "a server that does not answer fails the test"
    );
}

#[tokio::test]
async fn emails_are_sent_with_html_and_text_and_failures_are_classified() {
    let database = TestDatabase::with_modules("base_mail_server_send", &[&BaseModule]).await;
    let mut environment = database.environment().await;
    let catcher = SmtpCatcher::start().await;
    EgressPolicy::allow_private_networks();
    let server = mail_server(&mut environment, catcher.port).await;
    let settings = MailServerSettings::read(&mut environment, server)
        .await
        .unwrap();
    let email = OutgoingEmail {
        email_from: "\"Mitchell Admin\" <admin@example.com>".to_owned(),
        email_to: vec!["ana@example.com".to_owned()],
        subject: "Hello".to_owned(),
        body_html: "<p>Hi <b>Ana</b> &amp; team</p>".to_owned(),
        message_id: Some("<1.test@crisol>".to_owned()),
        ..OutgoingEmail::default()
    };
    SmtpDelivery::send(&settings, &email).await.unwrap();
    let messages = catcher.messages();
    assert_eq!(messages.len(), 1);
    assert!(messages[0].contains("Subject: Hello"));
    assert!(messages[0].contains("To: ana@example.com"));
    assert!(messages[0].contains("Hi Ana & team"), "a plain text part");
    assert!(messages[0].contains("text/html"));

    catcher.set_failing(true);
    let temporary = SmtpDelivery::send(&settings, &email).await.unwrap_err();
    assert!(temporary.temporary);
    catcher.set_failing(false);
    let refused = OutgoingEmail {
        email_to: vec![SmtpCatcher::REFUSED_RECIPIENT.to_owned()],
        ..email
    };
    let permanent = SmtpDelivery::send(&settings, &refused).await.unwrap_err();
    assert!(!permanent.temporary);
}
