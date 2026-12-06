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
