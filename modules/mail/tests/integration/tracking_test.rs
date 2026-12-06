use crisol_core::{FieldValues, Value};
use serde_json::json;

use crate::support::MailFixture;

#[tokio::test]
async fn creating_logs_a_note_and_the_creator_follows() {
    let fixture = MailFixture::create("mail_tracking_create").await;
    let mut admin = fixture.superuser().await;
    let (ana, ana_partner) = fixture.user(&mut admin, "ana", "email").await;
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(ana).await;
    let partner = fixture.partner(&mut environment, "Azure").await;
    let messages = fixture
        .messages(&mut environment, "res.partner", partner)
        .await;
    assert_eq!(messages.len(), 1);
    assert_eq!(
        messages[0].get("body"),
        Some(&Value::from("<p>Contact created</p>"))
    );
    assert_eq!(
        messages[0].get("message_type"),
        Some(&Value::from("notification"))
    );
    assert_eq!(
        messages[0].get("author_id"),
        Some(&Value::Integer(ana_partner))
    );
    assert_eq!(
        messages[0].get("subtype_id"),
        Some(&Value::Integer(
            fixture.reference(&mut environment, "mail.mt_note").await
        ))
    );
    assert_eq!(
        fixture
            .followers(&mut environment, "res.partner", partner)
            .await,
        vec![ana_partner]
    );
}

#[tokio::test]
async fn tracked_fields_log_their_old_and_new_values() {
    let fixture = MailFixture::create("mail_tracking_write").await;
    let mut admin = fixture.superuser().await;
    let (ana, _) = fixture.user(&mut admin, "ana", "email").await;
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(ana).await;
    let company = fixture.partner(&mut environment, "Holding").await;
    let partner = fixture.partner(&mut environment, "Azure").await;
    environment
        .browse("res.partner", vec![partner])
        .write(
            &mut environment,
            FieldValues::new()
                .with("email", "info@azure.example")
                .with("city", "Lima")
                .with("parent_id", company),
        )
        .await
        .unwrap();
    let messages = fixture
        .messages(&mut environment, "res.partner", partner)
        .await;
    assert_eq!(
        messages.len(),
        2,
        "the city is not tracked, one message for the rest"
    );
    let Some(Value::Ids(tracking_ids)) = messages[1].get("tracking_value_ids") else {
        panic!("tracking values expected");
    };
    assert_eq!(tracking_ids.len(), 2);
    let values = fixture
        .search(
            &mut environment,
            "mail.tracking.value",
            json!([[
                "mail_message_id",
                "=",
                messages[1].get("id").unwrap().to_json()
            ]]),
            &[
                "field_id",
                "old_value_char",
                "new_value_char",
                "new_value_integer",
            ],
        )
        .await;
    assert_eq!(
        values[0].get("old_value_char"),
        Some(&Value::from("azure@example.com"))
    );
    assert_eq!(
        values[0].get("new_value_char"),
        Some(&Value::from("info@azure.example"))
    );
    assert_eq!(
        values[1].get("new_value_integer"),
        Some(&Value::Integer(company))
    );
    assert_eq!(
        values[1].get("new_value_char"),
        Some(&Value::from("Holding"))
    );

    environment
        .browse("res.partner", vec![partner])
        .write(
            &mut environment,
            FieldValues::new().with("email", "info@azure.example"),
        )
        .await
        .unwrap();
    assert_eq!(
        fixture
            .messages(&mut environment, "res.partner", partner)
            .await
            .len(),
        2,
        "writing the same value logs nothing"
    );
}

#[tokio::test]
async fn deleting_a_record_deletes_its_messages_and_followers() {
    let fixture = MailFixture::create("mail_tracking_unlink").await;
    let mut admin = fixture.superuser().await;
    let (ana, _) = fixture.user(&mut admin, "ana", "email").await;
    admin.commit().await.unwrap();
    let mut environment = fixture.as_user(ana).await;
    let partner = fixture.partner(&mut environment, "Azure").await;
    environment
        .browse("res.partner", vec![partner])
        .unlink(&mut environment)
        .await
        .unwrap();
    assert!(
        fixture
            .messages(&mut environment, "res.partner", partner)
            .await
            .is_empty()
    );
    assert!(
        fixture
            .followers(&mut environment, "res.partner", partner)
            .await
            .is_empty()
    );
}
