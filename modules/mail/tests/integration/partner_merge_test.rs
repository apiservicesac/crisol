use crisol_core::{Domain, FieldValues, Value};
use crisol_orm::SearchOptions;
use serde_json::json;

use crate::support::MailFixture;

#[tokio::test]
async fn merging_contacts_followed_by_the_same_person_keeps_one_follower() {
    let fixture = MailFixture::create("mail_partner_merge").await;
    let mut environment = fixture.superuser().await;
    let kept = fixture.partner(&mut environment, "Andina Textiles").await;
    let merged = fixture.partner(&mut environment, "ANDINA TEXTILES").await;
    let follower = fixture.partner(&mut environment, "Lucía Quispe").await;
    for record in [kept, merged] {
        environment
            .create(
                "mail.followers",
                vec![
                    FieldValues::new()
                        .with("res_model", "res.partner")
                        .with("res_id", record)
                        .with("partner_id", follower),
                ],
            )
            .await
            .unwrap();
    }
    let wizard = environment
        .create(
            "base.partner.merge.automatic.wizard",
            vec![
                FieldValues::new()
                    .with("partner_ids", Value::Ids(vec![kept, merged]))
                    .with("dst_partner_id", kept),
            ],
        )
        .await
        .unwrap();
    wizard
        .call(&mut environment, "action_merge", json!({}))
        .await
        .unwrap();
    let followers = environment
        .search_count(
            "mail.followers",
            &Domain::equal("res_model", json!("res.partner"))
                .and(Domain::equal("partner_id", json!(follower)))
                .and(Domain::is_in("res_id", json!([kept, merged]))),
            &SearchOptions::new(),
        )
        .await
        .unwrap();
    assert_eq!(followers, 1);
}
