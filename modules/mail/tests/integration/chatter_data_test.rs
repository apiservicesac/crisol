use crisol_core::FieldValues;
use serde_json::json;

use crate::support::MailFixture;

#[tokio::test]
async fn the_chatter_gets_messages_tracking_followers_and_activities_at_once() {
    let fixture = MailFixture::create("mail_chatter_data").await;
    let mut admin = fixture.superuser().await;
    let (ana, ana_partner) = fixture.user(&mut admin, "ana", "inbox").await;
    admin.commit().await.unwrap();
    let mut environment = fixture.as_user(ana).await;
    let partner = fixture.partner(&mut environment, "Azure").await;
    environment
        .browse("res.partner", vec![partner])
        .write(
            &mut environment,
            FieldValues::new().with("phone", "+51 1 555"),
        )
        .await
        .unwrap();
    environment
        .create(
            "mail.activity",
            vec![
                FieldValues::new()
                    .with("res_model", "res.partner")
                    .with("res_id", partner)
                    .with("summary", "Send the offer"),
            ],
        )
        .await
        .unwrap();
    let data = environment
        .browse("res.partner", vec![partner])
        .call(&mut environment, "mail_thread_data", json!({}))
        .await
        .unwrap();
    assert_eq!(data["can_write"], true);
    assert_eq!(data["is_follower"], true);
    assert_eq!(data["followers"][0]["partner_id"], ana_partner);
    let messages = data["messages"].as_array().unwrap();
    assert_eq!(
        messages.len(),
        2,
        "newest first: the change, then the creation"
    );
    assert_eq!(messages[0]["tracking"][0]["field_label"], "Phone");
    assert_eq!(messages[0]["tracking"][0]["old_value"], false);
    assert_eq!(messages[0]["tracking"][0]["new_value"], "+51 1 555");
    assert_eq!(messages[1]["author"][0], ana_partner);
    assert_eq!(messages[1]["subtype"]["internal"], true);
    assert_eq!(data["activities"][0]["summary"], "Send the offer");
    assert_eq!(data["activities"][0]["state"], "today");
    assert_eq!(data["activities"][0]["user"][1], "ana");
}
