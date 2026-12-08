use crisol_core::{DomainParser, FieldValues, Value};
use crisol_orm::SearchOptions;
use serde_json::json;

use crate::support::MailFixture;

#[tokio::test]
async fn messages_followers_and_activities_follow_the_access_to_their_record() {
    let fixture = MailFixture::create("mail_access_document").await;
    let mut admin = fixture.superuser().await;
    let (bob, _) = fixture.user(&mut admin, "bob", "inbox").await;
    let open = fixture.partner(&mut admin, "Open").await;
    let secret = fixture.partner(&mut admin, "Secret").await;
    let administrator = fixture.reference(&mut admin, "base.user_admin").await;
    for partner in [open, secret] {
        admin
            .browse("res.partner", vec![partner])
            .call(&mut admin, "message_post", json!({"body": "<p>Note</p>"}))
            .await
            .unwrap();
        admin
            .create(
                "mail.activity",
                vec![
                    FieldValues::new()
                        .with("res_model", "res.partner")
                        .with("res_id", partner)
                        .with("user_id", administrator)
                        .with("summary", "Call"),
                ],
            )
            .await
            .unwrap();
    }
    admin
        .create(
            "crisol.grant",
            vec![
                FieldValues::new()
                    .with("name", "Bob does not see the secret contact")
                    .with("model", "res.partner")
                    .with("user_id", bob)
                    .with("effect", "restrict")
                    .with("operations", "read,write")
                    .with("domain", r#"[["name", "!=", "Secret"]]"#),
            ],
        )
        .await
        .unwrap();
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(bob).await;
    for model in ["mail.message", "mail.followers", "mail.activity"] {
        let field = if model == "mail.message" {
            "model"
        } else {
            "res_model"
        };
        let domain = DomainParser::parse(&json!([
            [field, "=", "res.partner"],
            ["res_id", "in", [open, secret]]
        ]))
        .unwrap();
        let rows = environment
            .search_read(model, &domain, &["res_id"], &SearchOptions::new())
            .await
            .unwrap();
        assert!(
            !rows.is_empty(),
            "{model}: Bob sees those of the open contact"
        );
        assert!(
            rows.iter()
                .all(|row| row.get("res_id") == Some(&Value::Integer(open))),
            "{model}: Bob sees none of the secret contact"
        );
    }
    assert!(
        environment
            .browse("res.partner", vec![secret])
            .call(&mut environment, "mail_thread_data", json!({}))
            .await
            .is_err()
    );
    assert!(
        environment
            .browse("res.partner", vec![open])
            .call(&mut environment, "mail_thread_data", json!({}))
            .await
            .is_ok()
    );
    assert!(
        environment
            .browse("res.partner", vec![secret])
            .call(
                &mut environment,
                "message_post",
                json!({"body": "<p>Hi</p>"})
            )
            .await
            .is_err(),
        "posting needs write access to the record"
    );
}

#[tokio::test]
async fn posting_takes_only_the_poster_s_own_unattached_files() {
    let fixture = MailFixture::create("mail_access_attachments").await;
    let mut admin = fixture.superuser().await;
    let (ana, _) = fixture.user(&mut admin, "ana", "inbox").await;
    let (bob, _) = fixture.user(&mut admin, "bob", "inbox").await;
    admin.commit().await.unwrap();
    let upload = |name: &str| {
        FieldValues::new()
            .with("name", name)
            .with("type", "url")
            .with("url", "https://example.com/file")
    };

    let mut environment = fixture.as_user(ana).await;
    let payroll = environment
        .create("ir.attachment", vec![upload("payroll.txt")])
        .await
        .unwrap()
        .ids()[0];
    environment.commit().await.unwrap();

    let mut environment = fixture.as_user(bob).await;
    let own = environment
        .create("ir.attachment", vec![upload("notes.txt")])
        .await
        .unwrap()
        .ids()[0];
    let contact = environment
        .create(
            "res.partner",
            vec![FieldValues::new().with("name", "Bob's contact")],
        )
        .await
        .unwrap()
        .ids()[0];
    environment
        .browse("res.partner", vec![contact])
        .call(
            &mut environment,
            "message_post",
            json!({"body": "<p>hi</p>", "attachment_ids": [payroll, own]}),
        )
        .await
        .unwrap();
    environment.commit().await.unwrap();

    let mut admin = fixture.superuser().await;
    let rows = admin
        .browse("ir.attachment", vec![payroll, own])
        .read(&mut admin, &["res_model", "res_id"])
        .await
        .unwrap();
    let attached_to = |row: &FieldValues| {
        (
            row.get("res_model")
                .and_then(Value::as_text)
                .map(str::to_owned),
            row.get("res_id").and_then(Value::as_integer).unwrap_or(0),
        )
    };
    assert_eq!(
        attached_to(&rows[0]),
        (None, 0),
        "another user's upload stays where it was"
    );
    assert_eq!(
        attached_to(&rows[1]),
        (Some("res.partner".to_owned()), contact),
        "the poster's own upload goes to the record"
    );
    let messages = fixture
        .search(
            &mut admin,
            "mail.message",
            json!([
                ["model", "=", "res.partner"],
                ["res_id", "=", contact],
                ["message_type", "=", "comment"]
            ]),
            &["attachment_ids"],
        )
        .await;
    assert_eq!(
        messages[0].get("attachment_ids"),
        Some(&Value::Ids(vec![own]))
    );
}

#[tokio::test]
async fn posted_bodies_are_sanitized_and_empty_messages_refused() {
    let fixture = MailFixture::create("mail_post_sanitized").await;
    let mut admin = fixture.superuser().await;
    let (ana, _) = fixture.user(&mut admin, "ana", "inbox").await;
    admin.commit().await.unwrap();

    let mut environment = fixture.as_user(ana).await;
    let contact = environment
        .create("res.partner", vec![FieldValues::new().with("name", "Eve")])
        .await
        .unwrap()
        .ids()[0];
    let posted = environment
        .browse("res.partner", vec![contact])
        .call(
            &mut environment,
            "message_post",
            json!({"body": "<p onclick=\"steal()\">hi<script>steal()</script></p>"}),
        )
        .await
        .unwrap();
    let message_id = posted
        .as_i64()
        .unwrap_or_else(|| posted[0].as_i64().unwrap());
    let body = environment
        .browse("mail.message", vec![message_id])
        .read(&mut environment, &["body"])
        .await
        .unwrap()[0]
        .get("body")
        .and_then(Value::as_text)
        .unwrap_or_default()
        .to_owned();
    assert!(body.contains("hi"), "{body}");
    assert!(
        !body.contains("script") && !body.contains("onclick"),
        "{body}"
    );
    let empty = environment
        .browse("res.partner", vec![contact])
        .call(&mut environment, "message_post", json!({"body": "  "}))
        .await;
    assert!(empty.is_err(), "an empty message is refused");
}
