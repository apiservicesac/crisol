use crisol_core::{Domain, FieldValues, Value};
use crisol_orm::SearchOptions;
use serde_json::json;

use crate::support::MailFixture;

#[tokio::test]
async fn blacklisted_addresses_mark_their_contacts_until_removed_with_a_reason() {
    let fixture = MailFixture::create("mail_blacklist").await;
    let mut environment = fixture.superuser().await;
    let partner = environment
        .create(
            "res.partner",
            vec![
                FieldValues::new()
                    .with("name", "Lucía Quispe")
                    .with("email", "Lucía Quispe <Lucia.Quispe@Andina.example>"),
            ],
        )
        .await
        .unwrap()
        .ids()[0];
    let read = async |environment: &mut crisol_orm::Environment| {
        environment
            .browse("res.partner", vec![partner])
            .read(environment, &["email_normalized", "is_blacklisted"])
            .await
            .unwrap()
            .remove(0)
    };
    let before = read(&mut environment).await;
    assert_eq!(
        before.get("email_normalized"),
        Some(&Value::from("lucia.quispe@andina.example"))
    );
    assert_eq!(before.get("is_blacklisted"), Some(&Value::Boolean(false)));

    let entry = environment
        .create(
            "mail.blacklist",
            vec![FieldValues::new().with("email", " LUCIA.QUISPE@andina.example ")],
        )
        .await
        .unwrap();
    let stored = entry.read(&mut environment, &["email"]).await.unwrap();
    assert_eq!(
        stored[0].get("email"),
        Some(&Value::from("lucia.quispe@andina.example"))
    );
    assert_eq!(
        read(&mut environment).await.get("is_blacklisted"),
        Some(&Value::Boolean(true))
    );

    let action = environment
        .browse("res.partner", vec![partner])
        .call(&mut environment, "mail_action_blacklist_remove", json!({}))
        .await
        .unwrap();
    assert_eq!(
        action["context"]["default_email"],
        json!("lucia.quispe@andina.example"),
        "{action}"
    );
    let wizard = environment
        .create(
            "mail.blacklist.remove",
            vec![
                FieldValues::new()
                    .with("email", "lucia.quispe@andina.example")
                    .with("reason", "Pidió volver a recibir correos"),
            ],
        )
        .await
        .unwrap();
    wizard
        .call(&mut environment, "action_unblacklist_apply", json!({}))
        .await
        .unwrap();
    assert_eq!(
        read(&mut environment).await.get("is_blacklisted"),
        Some(&Value::Boolean(false))
    );
    let notes = environment
        .search_read(
            "mail.message",
            &Domain::equal("model", json!("mail.blacklist"))
                .and(Domain::equal("res_id", json!(entry.ids()[0]))),
            &["body"],
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    let notes = notes
        .iter()
        .filter(|note| {
            note.get("body")
                .and_then(Value::as_text)
                .is_some_and(|body| body.contains("Unblock Reason: Pidió volver a recibir correos"))
        })
        .count();
    assert_eq!(notes, 1);

    let again = environment
        .browse("mail.blacklist", Vec::new())
        .call(
            &mut environment,
            "add_email",
            json!({ "email": "lucia.quispe@andina.example" }),
        )
        .await
        .unwrap();
    assert_eq!(
        again,
        json!(entry.ids()[0]),
        "an archived entry comes back instead of a duplicate"
    );
    assert_eq!(
        read(&mut environment).await.get("is_blacklisted"),
        Some(&Value::Boolean(true))
    );
}
