use crisol_core::Value;
use serde_json::json;

use crate::support::MailFixture;

#[tokio::test]
async fn messages_reach_followers_by_their_preference_and_notes_only_mentions() {
    let fixture = MailFixture::create("mail_notify_followers").await;
    let mut admin = fixture.superuser().await;
    let (ana, ana_partner) = fixture.user(&mut admin, "ana", "email").await;
    let (_, bob_partner) = fixture.user(&mut admin, "bob", "inbox").await;
    let (_, carla_partner) = fixture.user(&mut admin, "carla", "inbox").await;
    let customer = fixture.partner(&mut admin, "Customer").await;
    let partner = fixture.partner(&mut admin, "Azure").await;
    admin
        .browse("res.partner", vec![partner])
        .call(
            &mut admin,
            "message_subscribe",
            json!({"partner_ids": [bob_partner, customer]}),
        )
        .await
        .unwrap();
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(ana).await;
    let message = environment
        .browse("res.partner", vec![partner])
        .call(
            &mut environment,
            "message_post",
            json!({"body": "<p>Hello</p>", "subtype_xmlid": "mail.mt_comment"}),
        )
        .await
        .unwrap()
        .as_i64()
        .unwrap();
    let mut notified = fixture.notifications(&mut environment, message).await;
    notified.sort();
    let mut expected = vec![
        (bob_partner, "inbox".to_owned(), "ready".to_owned(), false),
        (customer, "email".to_owned(), "ready".to_owned(), true),
    ];
    expected.sort();
    assert_eq!(notified, expected, "the author is not told");
    assert!(
        fixture
            .followers(&mut environment, "res.partner", partner)
            .await
            .contains(&ana_partner),
        "the author follows"
    );
    let mails = fixture
        .search(
            &mut environment,
            "mail.mail",
            json!([["mail_message_id", "=", message]]),
            &["recipient_ids", "state", "body_html"],
        )
        .await;
    assert_eq!(mails.len(), 1);
    assert_eq!(
        mails[0].get("recipient_ids"),
        Some(&Value::Ids(vec![customer]))
    );
    assert!(
        mails[0]
            .get("body_html")
            .and_then(Value::as_text)
            .unwrap()
            .contains("Hello")
    );

    let note = environment
        .browse("res.partner", vec![partner])
        .call(
            &mut environment,
            "message_post",
            json!({"body": "<p>Internal</p>", "subtype_xmlid": "mail.mt_note", "partner_ids": [carla_partner, customer]}),
        )
        .await
        .unwrap()
        .as_i64()
        .unwrap();
    assert_eq!(
        fixture.notifications(&mut environment, note).await,
        vec![(carla_partner, "inbox".to_owned(), "ready".to_owned(), false)],
        "a note reaches the mentioned internal users only"
    );

    environment.commit().await.unwrap();
    let mut carla = fixture.as_user(fixture_user(&fixture, "carla").await).await;
    carla
        .browse("mail.notification", Vec::new())
        .call(&mut carla, "mark_as_read", json!({}))
        .await
        .unwrap();
    assert!(
        fixture.notifications(&mut carla, note).await[0].3,
        "marked read"
    );
}

async fn fixture_user(fixture: &MailFixture, login: &str) -> i64 {
    let mut environment = fixture.superuser().await;
    fixture
        .search(
            &mut environment,
            "res.users",
            json!([["login", "=", login]]),
            &["id"],
        )
        .await[0]
        .get("id")
        .and_then(Value::as_integer)
        .unwrap()
}

#[tokio::test]
async fn followers_choose_their_subtypes_and_others_need_write_access() {
    let fixture = MailFixture::create("mail_notify_subtypes").await;
    let mut admin = fixture.superuser().await;
    let (ana, ana_partner) = fixture.user(&mut admin, "ana", "inbox").await;
    let (_, bob_partner) = fixture.user(&mut admin, "bob", "inbox").await;
    let partner = fixture.partner(&mut admin, "Azure").await;
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(ana).await;
    environment
        .browse("res.partner", vec![partner])
        .call(&mut environment, "message_subscribe", json!({}))
        .await
        .unwrap();
    let followers = fixture
        .search(
            &mut environment,
            "mail.followers",
            json!([["res_model", "=", "res.partner"], ["res_id", "=", partner]]),
            &["id", "partner_id", "subtype_ids"],
        )
        .await;
    assert_eq!(followers.len(), 1);
    let discussions = fixture.reference(&mut environment, "mail.mt_comment").await;
    assert_eq!(
        followers[0].get("subtype_ids"),
        Some(&Value::Ids(vec![discussions]))
    );
    let follower_id = followers[0].get("id").and_then(Value::as_integer).unwrap();
    let choices = environment
        .browse("res.partner", vec![partner])
        .call(
            &mut environment,
            "mail_follower_subtypes",
            json!({"follower_id": follower_id}),
        )
        .await
        .unwrap();
    let followed: Vec<bool> = choices
        .as_array()
        .unwrap()
        .iter()
        .map(|choice| choice["followed"].as_bool().unwrap())
        .collect();
    assert_eq!(
        followed,
        vec![true, false, false],
        "Discussions, Activities, Note"
    );

    let note = fixture.reference(&mut environment, "mail.mt_note").await;
    environment
        .browse("res.partner", vec![partner])
        .call(
            &mut environment,
            "message_subscribe",
            json!({"partner_ids": [ana_partner], "subtype_ids": [discussions, note]}),
        )
        .await
        .unwrap();
    let followers = fixture
        .search(
            &mut environment,
            "mail.followers",
            json!([["res_model", "=", "res.partner"], ["res_id", "=", partner]]),
            &["subtype_ids"],
        )
        .await;
    assert_eq!(
        followers[0].get("subtype_ids"),
        Some(&Value::Ids(vec![discussions, note]))
    );

    environment
        .browse("res.partner", vec![partner])
        .call(
            &mut environment,
            "message_subscribe",
            json!({"partner_ids": [bob_partner]}),
        )
        .await
        .unwrap();
    environment
        .browse("res.partner", vec![partner])
        .call(
            &mut environment,
            "message_unsubscribe",
            json!({"partner_ids": [ana_partner, bob_partner]}),
        )
        .await
        .unwrap();
    assert!(
        fixture
            .followers(&mut environment, "res.partner", partner)
            .await
            .is_empty()
    );
}
